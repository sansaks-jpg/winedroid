use std::rc::Rc;

use crate::dex_interpreter::{DexExecutionResult, DexParkedExecution, DexValue};
use crate::error::Result;
use crate::framework::{
    FrameworkCall, FrameworkClassSpec, MethodSpec, ACC_ABSTRACT, ACC_INTERFACE, ACC_PUBLIC,
};

// cite: frameworks-base SurfaceView.java#SurfaceView, getHolder, setZOrderOnTop, setZOrderMediaOverlay
// cite: frameworks-base SurfaceHolder.java#SurfaceHolder, Callback, Callback2, addCallback, removeCallback, setFormat, getSurface
// cite: frameworks-base Surface.java#Surface, isValid, release
pub(crate) const CLASSES: &[FrameworkClassSpec] = &[
    FrameworkClassSpec {
        descriptor: "Landroid/view/SurfaceView;",
        superclass: Some("Landroid/view/View;"),
        interfaces: &[],
        modifiers: ACC_PUBLIC,
        new_instance: None,
        enum_constants: &[],
        static_fields: &[],
        instance_fields: &[],
        methods: &[
            MethodSpec {
                name: "<init>",
                proto: "(Landroid/content/Context;)V",
                handler: noop_void,
            },
            MethodSpec {
                name: "<init>",
                proto: "(Landroid/content/Context;Landroid/util/AttributeSet;)V",
                handler: noop_void,
            },
            MethodSpec {
                name: "<init>",
                proto: "(Landroid/content/Context;Landroid/util/AttributeSet;I)V",
                handler: noop_void,
            },
            MethodSpec {
                name: "<init>",
                proto: "(Landroid/content/Context;Landroid/util/AttributeSet;II)V",
                handler: noop_void,
            },
            MethodSpec {
                name: "getHolder",
                proto: "()Landroid/view/SurfaceHolder;",
                handler: get_holder,
            },
            MethodSpec {
                name: "setZOrderOnTop",
                proto: "(Z)V",
                handler: noop_void,
            },
            MethodSpec {
                name: "setZOrderMediaOverlay",
                proto: "(Z)V",
                handler: noop_void,
            },
        ],
    },
    FrameworkClassSpec {
        descriptor: "Landroid/view/SurfaceHolder;",
        superclass: None,
        interfaces: &[],
        modifiers: ACC_PUBLIC | ACC_INTERFACE | ACC_ABSTRACT,
        new_instance: None,
        enum_constants: &[],
        static_fields: &[],
        instance_fields: &[],
        methods: &[
            MethodSpec {
                name: "addCallback",
                proto: "(Landroid/view/SurfaceHolder$Callback;)V",
                handler: add_callback,
            },
            MethodSpec {
                name: "removeCallback",
                proto: "(Landroid/view/SurfaceHolder$Callback;)V",
                handler: noop_void,
            },
            MethodSpec {
                name: "setFormat",
                proto: "(I)V",
                handler: noop_void,
            },
            MethodSpec {
                name: "setFixedSize",
                proto: "(II)V",
                handler: noop_void,
            },
            MethodSpec {
                name: "setSizeFromLayout",
                proto: "()V",
                handler: noop_void,
            },
            MethodSpec {
                name: "setType",
                proto: "(I)V",
                handler: noop_void,
            },
            MethodSpec {
                name: "setKeepScreenOn",
                proto: "(Z)V",
                handler: noop_void,
            },
            MethodSpec {
                name: "getSurface",
                proto: "()Landroid/view/Surface;",
                handler: get_surface,
            },
            MethodSpec {
                name: "lockCanvas",
                proto: "()Landroid/graphics/Canvas;",
                handler: lock_canvas,
            },
            MethodSpec {
                name: "lockCanvas",
                proto: "(Landroid/graphics/Rect;)Landroid/graphics/Canvas;",
                handler: lock_canvas,
            },
            MethodSpec {
                name: "unlockCanvasAndPost",
                proto: "(Landroid/graphics/Canvas;)V",
                handler: unlock_canvas_and_post,
            },
            MethodSpec {
                name: "getSurfaceFrame",
                proto: "()Landroid/graphics/Rect;",
                handler: get_surface_frame,
            },
        ],
    },
    FrameworkClassSpec {
        descriptor: "Landroid/view/SurfaceHolder$Callback;",
        superclass: None,
        interfaces: &[],
        modifiers: ACC_PUBLIC | ACC_INTERFACE | ACC_ABSTRACT,
        new_instance: None,
        enum_constants: &[],
        static_fields: &[],
        instance_fields: &[],
        methods: &[],
    },
    FrameworkClassSpec {
        descriptor: "Landroid/view/SurfaceHolder$Callback2;",
        superclass: None,
        interfaces: &["Landroid/view/SurfaceHolder$Callback;"],
        modifiers: ACC_PUBLIC | ACC_INTERFACE | ACC_ABSTRACT,
        new_instance: None,
        enum_constants: &[],
        static_fields: &[],
        instance_fields: &[],
        methods: &[],
    },
    FrameworkClassSpec {
        descriptor: "Landroid/view/Surface;",
        superclass: Some("Ljava/lang/Object;"),
        interfaces: &["Landroid/os/Parcelable;"],
        modifiers: ACC_PUBLIC,
        new_instance: None,
        enum_constants: &[],
        static_fields: &[],
        instance_fields: &[],
        methods: &[
            MethodSpec {
                name: "isValid",
                proto: "()Z",
                handler: return_true,
            },
            MethodSpec {
                name: "release",
                proto: "()V",
                handler: noop_void,
            },
        ],
    },
];

fn noop_void(_call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    Ok(Some(DexExecutionResult::Void))
}

// cite: frameworks-base SurfaceView.java#updateSurface
fn add_callback(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(holder) = call.arg(0).cloned() else {
        return Ok(Some(DexExecutionResult::Void));
    };
    let Some(callback) = call.arg(1).cloned() else {
        return Ok(Some(DexExecutionResult::Void));
    };
    if matches!(callback, DexValue::Null) {
        return Ok(Some(DexExecutionResult::Void));
    }
    call.vm()
        .framework()
        .graphics
        .borrow_mut()
        .pending_surface_callbacks
        .push((holder, callback));
    Ok(Some(DexExecutionResult::Void))
}

fn return_true(_call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    Ok(Some(DexExecutionResult::Int(1)))
}

fn get_holder(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let key = call
        .arg(0)
        .map(|v| call.value_identity_key(v))
        .unwrap_or_default();
    Ok(Some(DexExecutionResult::Value(DexValue::Reference(
        Rc::from(format!("Landroid/view/SurfaceHolder;:{key}")),
    ))))
}

fn get_surface(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let key = call
        .arg(0)
        .map(|v| call.value_identity_key(v))
        .unwrap_or_default();
    Ok(Some(DexExecutionResult::Value(DexValue::Reference(
        Rc::from(format!("Landroid/view/Surface;:{key}")),
    ))))
}

// cite: frameworks-base SurfaceView.java#lockCanvas
fn lock_canvas(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    crate::trace::event("runtime", "SurfaceHolder.lockCanvas");
    let Some(holder) = call.arg(0).cloned() else {
        return Ok(None);
    };
    let holder_key = call.value_identity_key(&holder);
    let display = call.vm().display_size();
    let w = display.width() as i32;
    let h = display.height() as i32;
    let dirty = call.arg(1).and_then(|rect| {
        if matches!(rect, DexValue::Null | DexValue::Int(0)) {
            return None;
        }
        let read_i = |name: &str| {
            match call.read_field(
                rect,
                &crate::dex::DexFieldId {
                    class_descriptor: "Landroid/graphics/Rect;".to_owned(),
                    name: name.to_owned(),
                    type_descriptor: "I".to_owned(),
                },
            ) {
                Some(DexValue::Int(v)) => Some(v as f32),
                _ => None,
            }
        };
        let (l, t, r, b) = (read_i("left")?, read_i("top")?, read_i("right")?, read_i("bottom")?);
        if r > l && b > t {
            Some([l, t, r, b])
        } else {
            None
        }
    });
    if let Some(rect) = call.arg(1).cloned() {
        if !matches!(rect, DexValue::Null | DexValue::Int(0)) && dirty.is_none() {
            for (name, val) in [("left", 0), ("top", 0), ("right", w), ("bottom", h)] {
                call.write_field(
                    &rect,
                    &crate::dex::DexFieldId {
                        class_descriptor: "Landroid/graphics/Rect;".to_owned(),
                        name: name.to_owned(),
                        type_descriptor: "I".to_owned(),
                    },
                    DexValue::Int(val),
                );
            }
        }
    }
    let canvas = call
        .vm()
        .allocate_object("Landroid/graphics/Canvas;".to_owned());
    let width_field = crate::dex::DexFieldId {
        class_descriptor: "Landroid/graphics/Canvas;".to_owned(),
        name: "mWidth".to_owned(),
        type_descriptor: "I".to_owned(),
    };
    let height_field = crate::dex::DexFieldId {
        class_descriptor: "Landroid/graphics/Canvas;".to_owned(),
        name: "mHeight".to_owned(),
        type_descriptor: "I".to_owned(),
    };
    call.write_field(&canvas, &width_field, DexValue::Int(w));
    call.write_field(&canvas, &height_field, DexValue::Int(h));
    let canvas_key = call.value_identity_key(&canvas);
    call.vm()
        .raster_surface_holder_lock(&holder_key, &canvas_key, w, h, dirty);
    Ok(Some(DexExecutionResult::Value(canvas)))
}

// cite: frameworks-base SurfaceView.java#unlockCanvasAndPost
fn unlock_canvas_and_post(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    crate::trace::event("runtime", "SurfaceHolder.unlockCanvasAndPost");
    let Some(holder) = call.arg(0).cloned() else {
        return Ok(Some(DexExecutionResult::Void));
    };
    let Some(canvas) = call.arg(1).cloned() else {
        return Ok(Some(DexExecutionResult::Void));
    };
    let holder_key = call.value_identity_key(&holder);
    let canvas_key = call.value_identity_key(&canvas);
    let _ = call
        .vm()
        .raster_surface_holder_unlock_and_post(&holder_key, &canvas_key);
    let display = call.vm().display_size();
    let mut graphics = call.vm().framework().graphics.borrow_mut();
    let old_keys: Vec<String> = graphics
        .runtime_canvas_frames
        .iter()
        .filter(|frame| frame.root_view_key == holder_key && frame.canvas_key != canvas_key)
        .map(|frame| frame.canvas_key.clone())
        .collect();
    for old_key in old_keys {
        graphics.canvas_draw_ops.remove(&old_key);
    }
    graphics
        .runtime_canvas_frames
        .retain(|frame| frame.root_view_key != holder_key);
    graphics
        .runtime_canvas_frames
        .push(crate::framework::state::RuntimeCanvasFrame {
            root_view_key: holder_key,
            class_descriptor: "Landroid/view/SurfaceView;".to_owned(),
            x: 0,
            y: 0,
            width: display.width(),
            height: display.height(),
            canvas_key,
        });
    drop(graphics);
    let current = call.vm().current_guest_thread();
    let is_main = matches!(&current, DexValue::Reference(r) if r.as_ref() == "Ljava/lang/Thread;:main");
    if !is_main {
        return Ok(Some(DexExecutionResult::Parked(
            DexParkedExecution::with_park_timeout(16_666_667),
        )));
    }
    Ok(Some(DexExecutionResult::Void))
}

// cite: frameworks-base SurfaceView.java#getSurfaceFrame
fn get_surface_frame(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let display = call.vm().display_size();
    let rect = call
        .vm()
        .allocate_object("Landroid/graphics/Rect;".to_owned());
    for (name, val) in [
        ("left", 0),
        ("top", 0),
        ("right", display.width() as i32),
        ("bottom", display.height() as i32),
    ] {
        let field = crate::dex::DexFieldId {
            class_descriptor: "Landroid/graphics/Rect;".to_owned(),
            name: name.to_owned(),
            type_descriptor: "I".to_owned(),
        };
        call.write_field(&rect, &field, DexValue::Int(val));
    }
    Ok(Some(DexExecutionResult::Value(rect)))
}
