use std::collections::HashMap;
use std::hash::{BuildHasher, Hash};

use crate::dex_interpreter::DexValue;
use crate::framework::state::{
    CanvasDrawOp, RuntimeDialogButtonAction, SharedPreferencesEditorChange,
};
use crate::fxhash::{FxHashMap, FxHashSet};

use super::runtime::{DexRuntimeState, MainThreadTask, ParkedRuntimeAction};

// cite: art mark_sweep.cc#RunPhases, MarkingPhase, ReclaimPhase
const GC_ALLOCATION_THRESHOLD: u64 = 16_384;

#[inline]
fn parse_any_object_id_key(key: &str) -> Option<u64> {
    let rest = key.strip_prefix("object:")?;
    let digits = rest.split(':').next().unwrap_or(rest);
    digits.parse::<u64>().ok()
}

#[inline]
fn parse_iterator_storage_key(key: &str) -> Option<u64> {
    key.strip_prefix("iterator:")?.parse::<u64>().ok()
}

#[inline]
fn parse_iterator_id_from_reference(reference: &str) -> Option<u64> {
    let rest = reference.split(":iterator:").nth(1)?;
    let digits = rest.split(':').next().unwrap_or(rest);
    digits.parse::<u64>().ok()
}

struct ObjectMarks {
    marked: Vec<bool>,
    worklist: Vec<u64>,
}

impl ObjectMarks {
    fn new(max_id: usize) -> Self {
        Self {
            marked: vec![false; max_id],
            worklist: Vec::with_capacity(1024),
        }
    }

    #[inline]
    fn mark_id(&mut self, id: u64) {
        let Ok(index) = usize::try_from(id) else {
            return;
        };
        if index > 0 && index < self.marked.len() && !self.marked[index] {
            self.marked[index] = true;
            self.worklist.push(id);
        }
    }

    #[inline]
    fn is_marked(&self, id: u64) -> bool {
        usize::try_from(id)
            .ok()
            .and_then(|idx| self.marked.get(idx).copied())
            .unwrap_or(false)
    }
}

struct IteratorMarks {
    live: FxHashSet<u64>,
    worklist: Vec<u64>,
}

impl IteratorMarks {
    fn new() -> Self {
        Self {
            live: FxHashSet::default(),
            worklist: Vec::new(),
        }
    }

    #[inline]
    fn mark_reference(&mut self, reference: &str) {
        if let Some(iter_id) = parse_iterator_id_from_reference(reference) {
            if self.live.insert(iter_id) {
                self.worklist.push(iter_id);
            }
        }
    }
}

struct MarkState {
    objs: ObjectMarks,
    iters: IteratorMarks,
}

impl MarkState {
    fn new(max_id: usize) -> Self {
        Self {
            objs: ObjectMarks::new(max_id),
            iters: IteratorMarks::new(),
        }
    }

    #[inline]
    fn mark_id(&mut self, id: u64) {
        self.objs.mark_id(id);
    }

    #[inline]
    fn mark_value(&mut self, value: &DexValue) {
        match value {
            DexValue::Object(obj) => self.objs.mark_id(obj.id),
            DexValue::Reference(r) => self.iters.mark_reference(r),
            _ => {}
        }
    }

    #[inline]
    fn mark_key(&mut self, key: &str) {
        if let Some(id) = parse_any_object_id_key(key) {
            self.objs.mark_id(id);
        } else {
            self.iters.mark_reference(key);
        }
    }

    #[inline]
    fn is_marked(&self, id: u64) -> bool {
        self.objs.is_marked(id)
    }

    fn mark_canvas_op(&mut self, op: &CanvasDrawOp) {
        match op {
            CanvasDrawOp::Save
            | CanvasDrawOp::Restore
            | CanvasDrawOp::Translate { .. }
            | CanvasDrawOp::Scale { .. }
            | CanvasDrawOp::Rotate { .. } => {}
            CanvasDrawOp::ConcatMatrix { matrix } => self.mark_value(matrix),
            CanvasDrawOp::ClipRect { op, .. } | CanvasDrawOp::ClipPath { op, .. } => {
                self.mark_value(op);
            }
            CanvasDrawOp::Line { paint, .. }
            | CanvasDrawOp::Rect { paint, .. }
            | CanvasDrawOp::Circle { paint, .. }
            | CanvasDrawOp::RoundRect { paint, .. }
            | CanvasDrawOp::Text { paint, .. }
            | CanvasDrawOp::Path { paint, .. } => self.mark_value(paint),
            CanvasDrawOp::TextLayout { paint, layout, .. } => {
                self.mark_value(paint);
                self.mark_value(layout);
            }
            CanvasDrawOp::Bitmap {
                bitmap,
                source,
                destination,
                paint,
            } => {
                self.mark_value(bitmap);
                self.mark_value(source);
                self.mark_value(destination);
                self.mark_value(paint);
            }
            CanvasDrawOp::RenderNode { render_node } => self.mark_value(render_node),
        }
    }
}

fn shrink_map_if_sparse<K: Eq + Hash, V, S: BuildHasher>(map: &mut HashMap<K, V, S>) {
    if map.capacity() > 1024 && map.capacity() > map.len().saturating_mul(4) {
        map.shrink_to(map.len().saturating_mul(2));
    }
}

fn retain_object_keyed_map<V, S: BuildHasher>(map: &mut HashMap<String, V, S>, marked: &[bool]) {
    map.retain(|key, _| match parse_any_object_id_key(key) {
        Some(id) => usize::try_from(id)
            .ok()
            .and_then(|idx| marked.get(idx).copied())
            .unwrap_or(false),
        None => true,
    });
    shrink_map_if_sparse(map);
}

fn retain_tuple_object_keyed_map<K: Eq + Hash, V, S: BuildHasher>(
    map: &mut HashMap<(String, K), V, S>,
    marked: &[bool],
) {
    map.retain(|(key, _), _| match parse_any_object_id_key(key) {
        Some(id) => usize::try_from(id)
            .ok()
            .and_then(|idx| marked.get(idx).copied())
            .unwrap_or(false),
        None => true,
    });
    shrink_map_if_sparse(map);
}

struct SideEdges {
    object_to_objects: FxHashMap<u64, Vec<u64>>,
    object_to_iters: FxHashMap<u64, Vec<u64>>,
}

impl SideEdges {
    fn new() -> Self {
        Self {
            object_to_objects: FxHashMap::default(),
            object_to_iters: FxHashMap::default(),
        }
    }

    fn push_value(&mut self, owner_id: u64, value: &DexValue) {
        match value {
            DexValue::Object(child) => {
                self.object_to_objects
                    .entry(owner_id)
                    .or_default()
                    .push(child.id);
            }
            DexValue::Reference(r) => {
                if let Some(iter_id) = parse_iterator_id_from_reference(r) {
                    self.object_to_iters
                        .entry(owner_id)
                        .or_default()
                        .push(iter_id);
                }
            }
            _ => {}
        }
    }

    fn push_key(&mut self, owner_id: u64, target_key: &str) {
        if let Some(child_id) = parse_any_object_id_key(target_key) {
            self.object_to_objects
                .entry(owner_id)
                .or_default()
                .push(child_id);
        }
    }
}

impl DexRuntimeState {
    // cite: art mark_sweep.cc#RunPhases
    pub(super) fn maybe_collect_garbage(&self) {
        if self.heap.borrow().allocations_since_gc < GC_ALLOCATION_THRESHOLD {
            return;
        }
        self.collect_garbage();
    }

    // cite: art mark_sweep.cc#RunPhases, MarkingPhase, ReclaimPhase
    // cite: art gc_root.h#RootType
    pub(in crate::dex_run) fn collect_garbage(&self) {
        let max_id = usize::try_from(self.heap.borrow().next_object_id).unwrap_or(0);
        if max_id <= 1 {
            self.heap.borrow_mut().allocations_since_gc = 0;
            return;
        }

        let mut state = MarkState::new(max_id);
        let mut side_edges = SideEdges::new();

        self.mark_roots_and_side_edges(&mut state, &mut side_edges);
        self.mark_transitive_closure(&mut state, &side_edges);
        self.sweep_unmarked(&state);
    }

    fn mark_roots_and_side_edges(&self, state: &mut MarkState, side_edges: &mut SideEdges) {
        {
            let heap = self.heap.borrow();
            let objs = &mut state.objs;
            let iters = &mut state.iters;
            heap.static_fields
                .visit_gc_refs(&mut |id| objs.mark_id(id), &mut |r| iters.mark_reference(r));
            heap.reference_fields
                .visit_gc_refs(&mut |id| objs.mark_id(id), &mut |r| iters.mark_reference(r));
            heap.array_entries.visit_reference_gc_refs(
                &mut |id| objs.mark_id(id),
                &mut |r| iters.mark_reference(r),
            );
            for key in heap.enum_values.keys() {
                state.mark_key(key);
            }
            for (key, owner) in &heap.bootstrap_field_owners {
                state.mark_key(key);
                state.mark_value(&owner.value);
            }
            for value in heap.annotation_elements.values() {
                state.mark_value(value);
            }
        }

        {
            let vm = self.vm.borrow();
            state.mark_value(&vm.current_guest_thread);
            for task in &vm.main_thread_tasks {
                match task {
                    MainThreadTask::LaunchActivity { .. } => {}
                    MainThreadTask::InvalidateOptionsMenu { activity } => {
                        state.mark_value(activity);
                    }
                    MainThreadTask::StartThread { thread } => {
                        state.mark_value(thread);
                    }
                }
            }
            for (key, looper) in &vm.handler_loopers {
                state.mark_key(key);
                state.mark_value(looper);
            }
            for post in &vm.handler_posts {
                state.mark_key(&post.handler_key);
                state.mark_value(&post.runnable);
            }
            for callback in &vm.choreographer_frame_callbacks {
                state.mark_value(callback);
            }
            for delayed in &vm.choreographer_delayed_frame_callbacks {
                state.mark_value(&delayed.callback);
            }
            for runnable in &vm.choreographer_runnable_callbacks {
                state.mark_value(&runnable.action);
                state.mark_value(&runnable.token);
            }
            for (key, execution) in &vm.parked_threads {
                state.mark_key(key);
                let objs = &mut state.objs;
                let iters = &mut state.iters;
                execution
                    .visit_gc_refs(&mut |id| objs.mark_id(id), &mut |r| iters.mark_reference(r));
            }
            for action in vm.parked_runtime_actions.values() {
                match action {
                    ParkedRuntimeAction::ContinueClassInitialization(_)
                    | ParkedRuntimeAction::FinishClassInitialization(_) => {}
                    ParkedRuntimeAction::InvokeExactVoid { arguments, .. } => {
                        for arg in arguments {
                            state.mark_value(arg);
                        }
                    }
                    ParkedRuntimeAction::InvokeBuiltinVoid { invocation, .. } => {
                        for arg in &invocation.arguments {
                            state.mark_value(arg);
                        }
                    }
                }
            }
            for (key, value) in &vm.parked_thread_values {
                state.mark_key(key);
                state.mark_value(value);
            }
            for resume in &vm.thread_resumes {
                state.mark_value(&resume.thread);
                let objs = &mut state.objs;
                let iters = &mut state.iters;
                resume
                    .execution
                    .visit_gc_refs(&mut |id| objs.mark_id(id), &mut |r| iters.mark_reference(r));
            }
            for waiters in vm.class_initialization_waiters.values() {
                for waiter in waiters {
                    state.mark_value(&waiter.thread);
                    let objs = &mut state.objs;
                    let iters = &mut state.iters;
                    waiter.execution.visit_gc_refs(
                        &mut |id| objs.mark_id(id),
                        &mut |r| iters.mark_reference(r),
                    );
                }
            }
        }

        {
            let app = self.framework.app.borrow();
            for activity in &app.activity_stack {
                state.mark_value(&activity.receiver);
                if let Some((target, _)) = &activity.result_target {
                    state.mark_value(target);
                }
                if let Some(intent) = &activity.result_intent {
                    state.mark_value(intent);
                }
                if let Some(chrome) = &activity.saved_chrome {
                    if let Some(nav_click) = &chrome.action_bar_nav_click {
                        state.mark_value(nav_click);
                    }
                }
                for click in activity.adapter_item_clicks_snapshot.values() {
                    state.mark_value(&click.list_view);
                }
                for child in &activity.content_view_children_snapshot {
                    state.mark_value(child);
                }
            }
            if let Some(receiver) = &app.activity_receiver {
                state.mark_value(receiver);
            }
            if let Some(application) = &app.application_instance {
                state.mark_value(application);
            }
            if let Some(fragment) = &app.pending_fragment {
                state.mark_value(fragment);
            }
            if let Some(nav_click) = &app.action_bar_nav_click {
                state.mark_value(nav_click);
            }
            for (key, callbacks) in &app.activity_lifecycle_callbacks {
                state.mark_key(key);
                for cb in callbacks {
                    state.mark_value(cb);
                }
            }
            for (key, callbacks) in &app.component_callbacks {
                state.mark_key(key);
                for cb in callbacks {
                    state.mark_value(cb);
                }
            }
            for ((intent_key, _), value) in &app.intent_extras {
                if let Some(owner_id) = parse_any_object_id_key(intent_key) {
                    side_edges.push_value(owner_id, value);
                } else {
                    state.mark_value(value);
                }
            }
            for fragment in app.active_container_fragments.values() {
                state.mark_value(fragment);
            }
            for fragment in app.tagged_fragments.values() {
                state.mark_value(fragment);
            }
            for entry in &app.fragment_back_stack {
                state.mark_value(&entry.added_fragment);
                if let Some(prev) = &entry.previous_fragment {
                    state.mark_value(prev);
                }
                for child in &entry.previous_children {
                    state.mark_value(child);
                }
            }
            for listener in &app.fragment_back_stack_listeners {
                state.mark_value(listener);
            }
            for key in app.menus.keys() {
                state.mark_key(key);
            }
            for overlay in &app.active_menu_overlays {
                state.mark_key(&overlay.popup_key);
                state.mark_value(&overlay.list_view);
                if let Some(listener) = &overlay.menu_item_click_listener {
                    state.mark_value(listener);
                }
            }
            for dialog in &app.active_dialog_overlays {
                state.mark_key(&dialog.dialog_key);
                for button in &dialog.buttons {
                    if let RuntimeDialogButtonAction::DialogInterfaceClick {
                        dialog: dlg,
                        listener,
                        ..
                    } = &button.action
                    {
                        state.mark_value(dlg);
                        state.mark_value(listener);
                    }
                }
            }
        }

        {
            let view = self.framework.view.borrow();
            for root in &view.runtime_view_roots {
                state.mark_key(&root.view_key);
            }
            if let Some(focused) = &view.focused_view {
                state.mark_value(focused);
            }
            for target in view.dynamic_view_click_targets.values() {
                state.mark_value(target);
            }
            for (key, bound) in &view.adapter_bound_view {
                state.mark_key(key);
                state.mark_value(bound);
            }
            for click in view.adapter_item_clicks.values() {
                state.mark_value(&click.list_view);
            }
            for ((parent_key, _), child) in &view.inflated_view_children {
                state.mark_key(parent_key);
                state.mark_value(child);
            }
            for (id, parent) in view.view_parents.iter_id() {
                state.mark_id(id);
                state.mark_value(parent);
            }
            for parent in view.view_parents.iter_other_values() {
                state.mark_value(parent);
            }
            for (id, children) in view.view_group_children.iter_id() {
                state.mark_id(id);
                for child in children {
                    state.mark_value(child);
                }
            }
            for children in view.view_group_children.iter_other_values() {
                for child in children {
                    state.mark_value(child);
                }
            }
            for (key, listener) in &view.view_click_listeners {
                state.mark_key(key);
                state.mark_value(listener);
            }
            for key in view.view_declared_on_click_handlers.keys() {
                state.mark_key(key);
            }
            for ((key, _), tag) in &view.view_tags {
                state.mark_key(key);
                state.mark_value(tag);
            }
            for ((key, _), listener) in &view.adapter_item_click_listeners {
                state.mark_key(key);
                state.mark_value(listener);
            }
            for ((key, _), listener) in &view.adapter_item_long_click_listeners {
                state.mark_key(key);
                state.mark_value(listener);
            }
            for map in [
                &view.view_text_watchers,
                &view.view_attach_state_listeners,
                &view.view_tree_global_layout_listeners,
                &view.view_tree_draw_listeners,
                &view.view_tree_pre_draw_listeners,
                &view.view_tree_scroll_changed_listeners,
                &view.view_tree_window_focus_change_listeners,
                &view.view_tree_touch_mode_change_listeners,
                &view.accessibility_state_change_listeners,
                &view.accessibility_touch_exploration_state_change_listeners,
            ] {
                for (key, listeners) in map {
                    state.mark_key(key);
                    for listener in listeners {
                        state.mark_value(listener);
                    }
                }
            }
            for (key, entries) in &view.back_invoked_callbacks {
                state.mark_key(key);
                for (_, callback) in entries {
                    state.mark_value(callback);
                }
            }
        }

        {
            let window = self.framework.window.borrow();
            for win in &window.windows {
                state.mark_key(&win.key);
                state.mark_key(&win.token_key);
                if let Some(parent) = &win.parent_token_key {
                    state.mark_key(parent);
                }
                if let Some(owner) = &win.owner_activity_key {
                    state.mark_key(owner);
                }
                if let Some(root) = &win.root_view {
                    state.mark_value(root);
                }
                if let Some(root_key) = &win.root_view_key {
                    state.mark_key(root_key);
                }
                if let Some(dialog) = &win.dialog_obj {
                    state.mark_value(dialog);
                }
                if let Some(popup) = &win.popup_obj {
                    state.mark_value(popup);
                }
                if let Some(focused) = &win.focused_view {
                    state.mark_value(focused);
                }
                for entry in &win.back_dispatcher.entries {
                    state.mark_value(&entry.callback);
                }
            }
        }

        {
            let graphics = self.framework.graphics.borrow();
            for frame in &graphics.runtime_canvas_frames {
                state.mark_key(&frame.root_view_key);
                state.mark_key(&frame.canvas_key);
            }
            for (holder, callback) in &graphics.pending_surface_callbacks {
                state.mark_value(holder);
                state.mark_value(callback);
            }
            if let Some(canvas_key) = &graphics.active_canvas_key {
                state.mark_key(canvas_key);
            }
            for (key, node) in &graphics.view_render_nodes {
                state.mark_key(key);
                state.mark_value(node);
            }
            for (key, node) in &graphics.root_render_nodes {
                state.mark_key(key);
                state.mark_value(node);
            }
            for key in graphics.surface_holder_surfaces.keys() {
                state.mark_key(key);
            }
            for key in graphics.surface_holder_posted_frames.keys() {
                state.mark_key(key);
            }
            for ops in graphics.canvas_draw_ops.iter_other_values() {
                for op in ops {
                    state.mark_canvas_op(op);
                }
            }
            for ops in graphics.render_node_draw_ops.iter_other_values() {
                for op in ops {
                    state.mark_canvas_op(op);
                }
            }
            for (bmp_key, canvas_key) in &graphics.bitmap_canvas_owners {
                if let Some(owner_id) = parse_any_object_id_key(bmp_key) {
                    side_edges.push_key(owner_id, canvas_key);
                } else {
                    state.mark_key(canvas_key);
                }
            }
            for (canvas_key, holder_key) in &graphics.surface_canvas_holders {
                if let Some(owner_id) = parse_any_object_id_key(canvas_key) {
                    side_edges.push_key(owner_id, holder_key);
                } else {
                    state.mark_key(holder_key);
                }
            }
        }

        {
            let input = self.framework.input.borrow();
            if let Some(root) = &input.captured_root_view {
                state.mark_value(root);
            }
            if let Some(served) = &input.ime.served_view {
                state.mark_value(served);
            }
            if let Some(conn) = &input.ime.active_connection {
                state.mark_value(conn);
            }
            for listener in &input.clipboard.listeners {
                state.mark_value(listener);
            }
            for gd in input.gesture_detectors.iter_other_values() {
                state.mark_value(&gd.listener);
                if let Some(v) = &gd.double_tap_listener {
                    state.mark_value(v);
                }
                if let Some(v) = &gd.context_click_listener {
                    state.mark_value(v);
                }
                if let Some(v) = &gd.down_event {
                    state.mark_value(v);
                }
            }
            for sgd in input.scale_gesture_detectors.iter_other_values() {
                state.mark_value(&sgd.listener);
            }
            for kd in input.key_dispatcher_states.iter_other_values() {
                if let Some(v) = &kd.down_target {
                    state.mark_value(v);
                }
            }
            for ic in input.input_connections.iter_other_values() {
                state.mark_value(&ic.target_view);
            }
        }

        {
            let audio = self.framework.audio.borrow();
            for key in audio.audio_tracks.keys() {
                state.mark_key(key);
            }
            for key in audio.audio_track_builders.keys() {
                state.mark_key(key);
            }
            for key in audio.formats.keys() {
                state.mark_key(key);
            }
            for key in audio.attributes_streams.keys() {
                state.mark_key(key);
            }
            for key in audio.sound_pool_builders.keys() {
                state.mark_key(key);
            }
            for (key, pool) in &audio.sound_pools {
                state.mark_key(key);
                if let Some(listener) = &pool.on_load_complete_listener {
                    state.mark_value(listener);
                }
            }
            for (key, player) in &audio.media_players {
                state.mark_key(key);
                if let Some(v) = &player.receiver {
                    state.mark_value(v);
                }
                if let Some(v) = &player.on_prepared_listener {
                    state.mark_value(v);
                }
                if let Some(v) = &player.on_completion_listener {
                    state.mark_value(v);
                }
                if let Some(v) = &player.on_error_listener {
                    state.mark_value(v);
                }
            }
        }

        {
            let storage = self.framework.storage.borrow();
            for ((key, _), value) in &storage.shared_preferences_entries {
                state.mark_key(key);
                state.mark_value(value);
            }
            for (key, editor) in &storage.shared_preferences_editors {
                state.mark_key(key);
                state.mark_key(&editor.preferences_key);
                for change in &editor.changes {
                    if let SharedPreferencesEditorChange::Put { value, .. } = change {
                        state.mark_value(value);
                    }
                }
            }
            for key in storage.sqlite_database_paths.keys() {
                state.mark_key(key);
            }
            for key in storage.sqlite_guest_database_paths.keys() {
                state.mark_key(key);
            }
            for (key, cursor) in &storage.sqlite_cursors {
                state.mark_key(key);
                for row in &cursor.rows {
                    for value in row {
                        state.mark_value(value);
                    }
                }
            }
            for ((key, _), value) in &storage.sqlite_bind_values {
                state.mark_key(key);
                state.mark_value(value);
            }
            for key in storage.sqlite_statement_sql.keys() {
                state.mark_key(key);
            }
            for (key, db) in &storage.sqlite_statement_database {
                state.mark_key(key);
                state.mark_value(db);
            }
            for key in &storage.sqlite_open_helpers_opened {
                state.mark_key(key);
            }
            for key in storage.context_storage_kinds.keys() {
                state.mark_key(key);
            }
        }

        {
            let gles = self.framework.gles.borrow();
            for (key, surface) in &gles.gl_surface_views {
                state.mark_key(key);
                state.mark_value(&surface.view);
                if let Some(v) = &surface.config_chooser {
                    state.mark_value(v);
                }
                if let Some(v) = &surface.renderer {
                    state.mark_value(v);
                }
                if let Some(v) = &surface.egl_config {
                    state.mark_value(v);
                }
                if let Some(v) = &surface.gl_thread {
                    state.mark_value(v);
                }
                if let Some(v) = &surface.gl10 {
                    state.mark_value(v);
                }
                for event in &surface.queued_events {
                    state.mark_value(event);
                }
            }
        }

        {
            let resources = self.framework.resources.borrow();
            for key in resources.themes.keys() {
                state.mark_key(key);
            }
            for key in resources.xml_parsers.keys() {
                state.mark_key(key);
            }
            for key in resources.asset_fds.keys() {
                state.mark_key(key);
            }
            for key in resources.file_descriptors.keys() {
                state.mark_key(key);
            }
        }

        {
            let collections = self.framework.collections.borrow();
            for map in collections.map_entries.iter_other_values() {
                for (k, v) in map.values() {
                    state.mark_value(k);
                    state.mark_value(v);
                }
            }
            for list in collections.list_entries.iter_other_values() {
                for item in list {
                    state.mark_value(item);
                }
            }
            for sub in collections.list_sub_lists.iter_other_values() {
                state.mark_key(&sub.parent_key);
            }
            for sparse in collections.sparse_array_entries.iter_other_values() {
                for (_, value) in sparse {
                    state.mark_value(value);
                }
            }
            for sparse in collections.long_sparse_array_entries.iter_other_values() {
                for (_, value) in sparse {
                    state.mark_value(value);
                }
            }
            for value in collections.atomic_reference_values.iter_other_values() {
                state.mark_value(value);
            }
            for value in collections.weak_reference_values.iter_other_values() {
                state.mark_value(value);
            }
            for provider in collections.content_providers.values() {
                state.mark_value(provider);
            }
            for (key, (k, v)) in &collections.map_entry_objects {
                if let Some(owner_id) = parse_any_object_id_key(key) {
                    side_edges.push_value(owner_id, k);
                    side_edges.push_value(owner_id, v);
                } else if parse_iterator_id_from_reference(key).is_none() {
                    state.mark_value(k);
                    state.mark_value(v);
                }
            }
            for (key, cmp) in &collections.tree_set_comparators {
                if let Some(owner_id) = parse_any_object_id_key(key) {
                    side_edges.push_value(owner_id, cmp);
                } else {
                    state.mark_value(cmp);
                }
            }
            for (key, items) in &collections.iterator_entries {
                if let Some(owner_id) = parse_any_object_id_key(key) {
                    for item in items {
                        side_edges.push_value(owner_id, item);
                    }
                } else if parse_iterator_storage_key(key).is_none() {
                    for item in items {
                        state.mark_value(item);
                    }
                }
            }
            for (key, source) in &collections.iterator_sources {
                if let Some(owner_id) = parse_any_object_id_key(key) {
                    side_edges.push_key(owner_id, source);
                } else if parse_iterator_storage_key(key).is_none() {
                    state.mark_key(source);
                }
            }
            for ((key, _), value) in &collections.json_entries {
                if let Some(owner_id) = parse_any_object_id_key(key) {
                    side_edges.push_value(owner_id, value);
                } else {
                    state.mark_value(value);
                }
            }
            for ((key, _), value) in &collections.bundle_entries {
                if let Some(owner_id) = parse_any_object_id_key(key) {
                    side_edges.push_value(owner_id, value);
                } else {
                    state.mark_value(value);
                }
            }
            for ((key, _), value) in &collections.content_values_entries {
                if let Some(owner_id) = parse_any_object_id_key(key) {
                    side_edges.push_value(owner_id, value);
                } else {
                    state.mark_value(value);
                }
            }
            for (key, waiters) in &collections.condition_waiters {
                if let Some(owner_id) = parse_any_object_id_key(key) {
                    for waiter in waiters {
                        side_edges.push_value(owner_id, waiter);
                    }
                } else {
                    for waiter in waiters {
                        state.mark_value(waiter);
                    }
                }
            }
        }

        {
            let text = self.framework.text.borrow();
            for (key, spans) in &text.spannable_spans {
                if let Some(owner_id) = parse_any_object_id_key(key) {
                    for span in spans {
                        side_edges.push_value(owner_id, &span.value);
                    }
                } else {
                    for span in spans {
                        state.mark_value(&span.value);
                    }
                }
            }
        }
    }

    fn mark_transitive_closure(&self, state: &mut MarkState, side_edges: &SideEdges) {
        let heap = self.heap.borrow();
        let collections = self.framework.collections.borrow();
        let graphics = self.framework.graphics.borrow();
        let input = self.framework.input.borrow();

        loop {
            while let Some(id) = state.objs.worklist.pop() {
                {
                    let objs = &mut state.objs;
                    let iters = &mut state.iters;
                    heap.instance_fields.visit_object_field_gc_refs(
                        id,
                        &mut |child| objs.mark_id(child),
                        &mut |r| iters.mark_reference(r),
                    );
                    heap.array_entries.visit_object_array_gc_refs(
                        id,
                        &mut |child| objs.mark_id(child),
                        &mut |r| iters.mark_reference(r),
                    );
                }

                if let Some(children) = side_edges.object_to_objects.get(&id) {
                    for &child in children {
                        state.objs.mark_id(child);
                    }
                }
                if let Some(iter_children) = side_edges.object_to_iters.get(&id) {
                    for &iter_id in iter_children {
                        if state.iters.live.insert(iter_id) {
                            state.iters.worklist.push(iter_id);
                        }
                    }
                }

                if let Some(map) = collections.map_entries.get_id(id) {
                    for (k, v) in map.values() {
                        state.mark_value(k);
                        state.mark_value(v);
                    }
                }
                if let Some(list) = collections.list_entries.get_id(id) {
                    for item in list {
                        state.mark_value(item);
                    }
                }
                if let Some(sub) = collections.list_sub_lists.get_id(id) {
                    state.mark_key(&sub.parent_key);
                }
                if let Some(sparse) = collections.sparse_array_entries.get_id(id) {
                    for (_, value) in sparse {
                        state.mark_value(value);
                    }
                }
                if let Some(sparse) = collections.long_sparse_array_entries.get_id(id) {
                    for (_, value) in sparse {
                        state.mark_value(value);
                    }
                }
                if let Some(value) = collections.atomic_reference_values.get_id(id) {
                    state.mark_value(value);
                }
                if let Some(value) = collections.weak_reference_values.get_id(id) {
                    state.mark_value(value);
                }

                if let Some(ops) = graphics.canvas_draw_ops.get_id(id) {
                    for op in ops {
                        state.mark_canvas_op(op);
                    }
                }
                if let Some(ops) = graphics.render_node_draw_ops.get_id(id) {
                    for op in ops {
                        state.mark_canvas_op(op);
                    }
                }

                if let Some(gd) = input.gesture_detectors.get_id(id) {
                    state.mark_value(&gd.listener);
                    if let Some(v) = &gd.double_tap_listener {
                        state.mark_value(v);
                    }
                    if let Some(v) = &gd.context_click_listener {
                        state.mark_value(v);
                    }
                    if let Some(v) = &gd.down_event {
                        state.mark_value(v);
                    }
                }
                if let Some(sgd) = input.scale_gesture_detectors.get_id(id) {
                    state.mark_value(&sgd.listener);
                }
                if let Some(kd) = input.key_dispatcher_states.get_id(id) {
                    if let Some(v) = &kd.down_target {
                        state.mark_value(v);
                    }
                }
                if let Some(ic) = input.input_connections.get_id(id) {
                    state.mark_value(&ic.target_view);
                }
            }

            let Some(iter_id) = state.iters.worklist.pop() else {
                break;
            };
            let iter_key = format!("iterator:{iter_id}");
            if let Some(items) = collections.iterator_entries.get(&iter_key) {
                for item in items {
                    state.mark_value(item);
                    if let DexValue::Reference(r) = item {
                        if let Some((k, v)) = collections.map_entry_objects.get(r.as_ref()) {
                            state.mark_value(k);
                            state.mark_value(v);
                        }
                    }
                }
            }
            if let Some(source) = collections.iterator_sources.get(&iter_key) {
                state.mark_key(source);
            }
        }
    }

    fn sweep_unmarked(&self, state: &MarkState) {
        let min_recyclable = self
            .framework
            .app
            .borrow()
            .activity_stack
            .last()
            .map(|activity| activity.object_start)
            .unwrap_or(0);

        let mut freed_iter_ids = Vec::new();
        {
            let mut collections = self.framework.collections.borrow_mut();
            collections.map_entries.retain_ids(|id| state.is_marked(id));
            collections.map_entry_objects.retain(|key, _| {
                if let Some(id) = parse_any_object_id_key(key) {
                    return state.is_marked(id);
                }
                if let Some(iter_id) = parse_iterator_id_from_reference(key) {
                    return state.iters.live.contains(&iter_id);
                }
                true
            });
            shrink_map_if_sparse(&mut collections.map_entry_objects);
            collections
                .list_entries
                .retain_ids(|id| state.is_marked(id));
            collections
                .list_sub_lists
                .retain_ids(|id| state.is_marked(id));
            retain_object_keyed_map(&mut collections.tree_set_comparators, &state.objs.marked);

            collections.iterator_entries.retain(|key, _| {
                if let Some(iter_id) = parse_iterator_storage_key(key) {
                    let keep = state.iters.live.contains(&iter_id);
                    if !keep {
                        freed_iter_ids.push(iter_id);
                    }
                    return keep;
                }
                if let Some(id) = parse_any_object_id_key(key) {
                    return state.is_marked(id);
                }
                true
            });
            shrink_map_if_sparse(&mut collections.iterator_entries);

            let retain_iter_map = |key: &String| {
                if let Some(iter_id) = parse_iterator_storage_key(key) {
                    return state.iters.live.contains(&iter_id);
                }
                if let Some(id) = parse_any_object_id_key(key) {
                    return state.is_marked(id);
                }
                true
            };
            collections
                .iterator_positions
                .retain(|key, _| retain_iter_map(key));
            shrink_map_if_sparse(&mut collections.iterator_positions);
            collections
                .iterator_sources
                .retain(|key, _| retain_iter_map(key));
            shrink_map_if_sparse(&mut collections.iterator_sources);
            collections
                .iterator_last_returned_indices
                .retain(|key, _| retain_iter_map(key));
            shrink_map_if_sparse(&mut collections.iterator_last_returned_indices);

            collections
                .sparse_array_entries
                .retain_ids(|id| state.is_marked(id));
            collections
                .long_sparse_array_entries
                .retain_ids(|id| state.is_marked(id));
            retain_tuple_object_keyed_map(&mut collections.json_entries, &state.objs.marked);
            retain_tuple_object_keyed_map(&mut collections.bundle_entries, &state.objs.marked);
            retain_tuple_object_keyed_map(
                &mut collections.content_values_entries,
                &state.objs.marked,
            );
            retain_object_keyed_map(&mut collections.random_seeds, &state.objs.marked);
            collections
                .atomic_boolean_values
                .retain_ids(|id| state.is_marked(id));
            collections
                .atomic_integer_values
                .retain_ids(|id| state.is_marked(id));
            collections
                .atomic_reference_values
                .retain_ids(|id| state.is_marked(id));
            collections
                .weak_reference_values
                .retain_ids(|id| state.is_marked(id));
            retain_object_keyed_map(&mut collections.condition_waiters, &state.objs.marked);
        }

        {
            let mut heap = self.heap.borrow_mut();
            heap.set_min_recyclable_object_id(min_recyclable);
            heap.allocations_since_gc = 0;

            let mut freed = Vec::new();
            heap.instance_fields
                .sweep_unmarked(&state.objs.marked, &mut freed);
            heap.array_entries.sweep_unmarked(&state.objs.marked);
            for &id in &freed {
                if let Ok(idx) = usize::try_from(id) {
                    if idx < heap.enum_ordinals.len() {
                        heap.enum_ordinals[idx] = -1;
                    }
                }
                if id >= min_recyclable {
                    heap.free_object_ids.push(id);
                } else {
                    heap.deferred_free_object_ids.push(id);
                }
            }
            for iter_id in freed_iter_ids {
                if !state.is_marked(iter_id) && heap.instance_fields.object_class_rc(iter_id).is_none()
                {
                    if iter_id >= min_recyclable {
                        heap.free_object_ids.push(iter_id);
                    } else {
                        heap.deferred_free_object_ids.push(iter_id);
                    }
                }
            }
        }

        {
            let mut text = self.framework.text.borrow_mut();
            text.string_values.retain_ids(|id| state.is_marked(id));
            text.string_builder_values
                .retain_ids(|id| state.is_marked(id));
            retain_object_keyed_map(&mut text.string_writer_values, &state.objs.marked);
            retain_object_keyed_map(&mut text.string_reader_values, &state.objs.marked);
            retain_object_keyed_map(&mut text.spannable_spans, &state.objs.marked);
            retain_object_keyed_map(&mut text.regex_patterns, &state.objs.marked);
            retain_object_keyed_map(&mut text.regex_matchers, &state.objs.marked);
            retain_object_keyed_map(&mut text.number_format_values, &state.objs.marked);
            retain_object_keyed_map(&mut text.big_decimal_values, &state.objs.marked);
            retain_object_keyed_map(&mut text.big_integer_values, &state.objs.marked);
            retain_object_keyed_map(&mut text.math_context_values, &state.objs.marked);
        }

        {
            let mut graphics = self.framework.graphics.borrow_mut();
            graphics.matrix_values.retain_ids(|id| state.is_marked(id));
            graphics.path_ops.retain_ids(|id| state.is_marked(id));
            retain_object_keyed_map(&mut graphics.bitmap_encoded_images, &state.objs.marked);
            retain_object_keyed_map(&mut graphics.bitmap_pixels, &state.objs.marked);
            retain_object_keyed_map(&mut graphics.bitmap_raster_surfaces, &state.objs.marked);
            retain_object_keyed_map(&mut graphics.bitmap_raster_images, &state.objs.marked);
            retain_object_keyed_map(&mut graphics.bitmap_canvas_owners, &state.objs.marked);
            retain_object_keyed_map(&mut graphics.surface_canvas_holders, &state.objs.marked);
            retain_object_keyed_map(&mut graphics.typeface_assets, &state.objs.marked);
            graphics
                .canvas_draw_ops
                .retain_ids(|id| state.is_marked(id));
            graphics
                .render_node_draw_ops
                .retain_ids(|id| state.is_marked(id));
            graphics
                .render_node_generations
                .retain_ids(|id| state.is_marked(id));
        }

        {
            let mut input = self.framework.input.borrow_mut();
            input.motion_events.retain_ids(|id| state.is_marked(id));
            input.velocity_trackers.retain_ids(|id| state.is_marked(id));
            input.gesture_detectors.retain_ids(|id| state.is_marked(id));
            input
                .scale_gesture_detectors
                .retain_ids(|id| state.is_marked(id));
            input.scrollers.retain_ids(|id| state.is_marked(id));
            input
                .view_scroll_offsets
                .retain_ids(|id| state.is_marked(id));
            input.key_events.retain_ids(|id| state.is_marked(id));
            input
                .key_dispatcher_states
                .retain_ids(|id| state.is_marked(id));
            input.input_connections.retain_ids(|id| state.is_marked(id));
            input.clipboard.clips.retain_ids(|id| state.is_marked(id));
            input
                .clipboard
                .clip_items
                .retain_ids(|id| state.is_marked(id));
            input
                .clipboard
                .clip_descriptions
                .retain_ids(|id| state.is_marked(id));
        }

        {
            let mut nio = self.framework.nio.borrow_mut();
            nio.buffers.retain_ids(|id| state.is_marked(id));
        }

        {
            let mut io_net = self.framework.io_net.borrow_mut();
            retain_object_keyed_map(&mut io_net.input_stream_values, &state.objs.marked);
            retain_object_keyed_map(&mut io_net.byte_array_output_streams, &state.objs.marked);
            retain_object_keyed_map(&mut io_net.sax_attributes, &state.objs.marked);
            retain_object_keyed_map(&mut io_net.server_sockets, &state.objs.marked);
            retain_object_keyed_map(&mut io_net.sockets, &state.objs.marked);
            retain_object_keyed_map(&mut io_net.socket_output_streams, &state.objs.marked);
        }

        {
            let mut resources = self.framework.resources.borrow_mut();
            retain_object_keyed_map(&mut resources.typed_arrays, &state.objs.marked);
        }

        {
            let mut app = self.framework.app.borrow_mut();
            retain_tuple_object_keyed_map(&mut app.intent_extras, &state.objs.marked);
        }
    }
}

#[cfg(test)]
mod tests {
    use std::rc::Rc;

    use crate::dex::DexFieldId;
    use crate::dex_interpreter::{DexObjectRef, DexValue};

    use super::*;

    // cite: art mark_sweep.cc#RunPhases, MarkingPhase, ReclaimPhase
    #[test]
    fn art_mark_sweep_reclaims_unreachable_and_recycles_ids() {
        let state = DexRuntimeState::new();
        let (root_id, child_id, dead_id, dead_iter_id) = {
            let mut heap = state.heap.borrow_mut();
            let r = heap.alloc_object_id();
            let c = heap.alloc_object_id();
            let d = heap.alloc_object_id();
            let it = heap.alloc_object_id();
            heap.instance_fields
                .register_object_id(r, "Ljava/lang/Object;");
            heap.instance_fields
                .register_object_id(c, "Ljava/lang/Object;");
            heap.instance_fields
                .register_object_id(d, "Ljava/math/BigInteger;");
            heap.set_field(
                &format!("object:{r}"),
                "Ljava/lang/Object;.child:Ljava/lang/Object;",
                DexValue::Object(DexObjectRef {
                    id: c,
                    class_descriptor: Rc::from("Ljava/lang/Object;"),
                }),
            );
            heap.static_fields.insert(
                &DexFieldId {
                    class_descriptor: "LTest;".to_owned(),
                    type_descriptor: "Ljava/lang/Object;".to_owned(),
                    name: "ROOT".to_owned(),
                },
                DexValue::Object(DexObjectRef {
                    id: r,
                    class_descriptor: Rc::from("Ljava/lang/Object;"),
                }),
            );
            (r, c, d, it)
        };
        state
            .framework
            .text
            .borrow_mut()
            .big_integer_values
            .insert(format!("object:{dead_id}"), "12345".to_owned());
        state
            .framework
            .collections
            .borrow_mut()
            .iterator_entries
            .insert(format!("iterator:{dead_iter_id}"), vec![DexValue::Int(1)]);

        state.collect_garbage();

        {
            let heap = state.heap.borrow();
            assert!(heap.instance_fields.object_class_rc(root_id).is_some());
            assert!(heap.instance_fields.object_class_rc(child_id).is_some());
            assert!(heap.instance_fields.object_class_rc(dead_id).is_none());
        }
        assert!(
            !state
                .framework
                .text
                .borrow()
                .big_integer_values
                .contains_key(&format!("object:{dead_id}"))
        );
        assert!(
            !state
                .framework
                .collections
                .borrow()
                .iterator_entries
                .contains_key(&format!("iterator:{dead_iter_id}"))
        );

        let reused_a = state.heap.borrow_mut().alloc_object_id();
        let reused_b = state.heap.borrow_mut().alloc_object_id();
        assert!((reused_a == dead_id && reused_b == dead_iter_id)
            || (reused_a == dead_iter_id && reused_b == dead_id));
    }
}
