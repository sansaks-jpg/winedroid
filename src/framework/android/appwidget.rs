use std::rc::Rc;

use crate::dex::DexFieldId;
use crate::dex_interpreter::{DexExecutionResult, DexValue};
use crate::error::Result;
use crate::framework::{FrameworkCall, FrameworkClassSpec, MethodSpec, ACC_PUBLIC};

// cite: frameworks-base AppWidgetHostView.java#AppWidgetHostView, getDefaultPaddingForWidget
// cite: frameworks-base AppWidgetManager.java#AppWidgetManager, getInstance
pub(crate) const CLASSES: &[FrameworkClassSpec] = &[
    FrameworkClassSpec {
        descriptor: "Landroid/appwidget/AppWidgetHostView;",
        superclass: Some("Landroid/widget/FrameLayout;"),
        interfaces: &[],
        modifiers: ACC_PUBLIC,
        new_instance: None,
        enum_constants: &[],
        static_fields: &[],
        instance_fields: &[],
        methods: &[
            // cite: frameworks-base AppWidgetHostView.java#getDefaultPaddingForWidget
            MethodSpec {
                name: "getDefaultPaddingForWidget",
                proto: "(Landroid/content/Context;Landroid/content/ComponentName;Landroid/graphics/Rect;)Landroid/graphics/Rect;",
                handler: get_default_padding_for_widget,
            },
        ],
    },
    FrameworkClassSpec {
        descriptor: "Landroid/appwidget/AppWidgetManager;",
        superclass: Some("Ljava/lang/Object;"),
        interfaces: &[],
        modifiers: ACC_PUBLIC,
        new_instance: None,
        enum_constants: &[],
        static_fields: &[],
        instance_fields: &[],
        methods: &[
            // cite: frameworks-base AppWidgetManager.java#getInstance
            MethodSpec {
                name: "getInstance",
                proto: "(Landroid/content/Context;)Landroid/appwidget/AppWidgetManager;",
                handler: app_widget_manager_get_instance,
            },
        ],
    },
    // cite: frameworks-base AppWidgetHost.java#AppWidgetHost, startListening, stopListening
    FrameworkClassSpec {
        descriptor: "Landroid/appwidget/AppWidgetHost;",
        superclass: Some("Ljava/lang/Object;"),
        interfaces: &[],
        modifiers: ACC_PUBLIC,
        new_instance: None,
        enum_constants: &[],
        static_fields: &[],
        instance_fields: &[],
        methods: &[
            MethodSpec {
                name: "<init>",
                proto: "(Landroid/content/Context;I)V",
                handler: noop_void,
            },
            MethodSpec {
                name: "startListening",
                proto: "()V",
                handler: noop_void,
            },
            MethodSpec {
                name: "stopListening",
                proto: "()V",
                handler: noop_void,
            },
            // cite: frameworks-base AppWidgetHost.java#deleteHost
            MethodSpec {
                name: "deleteHost",
                proto: "()V",
                handler: noop_void,
            },
        ],
    },
];

fn noop_void(_call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    Ok(Some(DexExecutionResult::Void))
}

fn app_widget_manager_get_instance(
    _call: &mut FrameworkCall<'_>,
) -> Result<Option<DexExecutionResult>> {
    Ok(Some(DexExecutionResult::Value(DexValue::Reference(
        Rc::from("Landroid/appwidget/AppWidgetManager;:appwidget"),
    ))))
}

fn get_default_padding_for_widget(
    call: &mut FrameworkCall<'_>,
) -> Result<Option<DexExecutionResult>> {
    let Some([_context, _component, padding]) = call.args() else {
        return Ok(None);
    };
    let rect = if call.value_is_object_like(padding) {
        padding.clone()
    } else {
        call.alloc_object("Landroid/graphics/Rect;")
    };
    for name in ["left", "top", "right", "bottom"] {
        if !call.write_field(
            &rect,
            &DexFieldId {
                class_descriptor: "Landroid/graphics/Rect;".to_owned(),
                type_descriptor: "I".to_owned(),
                name: name.to_owned(),
            },
            DexValue::Int(0),
        ) {
            return Ok(None);
        }
    }
    Ok(Some(DexExecutionResult::Value(rect)))
}
