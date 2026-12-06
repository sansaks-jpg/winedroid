use crate::dex::{DexMethodId, DexProto};
use crate::dex_interpreter::{DexExecutionResult, DexValue};
use crate::error::Result;
use crate::framework::{FrameworkCall, FrameworkClassSpec, MethodSpec, ACC_ABSTRACT, ACC_PUBLIC};

// cite: frameworks-base ContentResolver.java#ContentResolver, query, call, applyBatch, registerContentObserver, unregisterContentObserver
pub(crate) const CLASSES: &[FrameworkClassSpec] = &[FrameworkClassSpec {
    descriptor: "Landroid/content/ContentResolver;",
    superclass: Some("Ljava/lang/Object;"),
    interfaces: &[],
    modifiers: ACC_PUBLIC | ACC_ABSTRACT,
    new_instance: None,
    enum_constants: &[],
    static_fields: &[],
    instance_fields: &[],
    methods: &[
        // cite: frameworks-base ContentResolver.java#registerContentObserver
        MethodSpec {
            name: "registerContentObserver",
            proto: "(Landroid/net/Uri;ZLandroid/database/ContentObserver;)V",
            handler: register_content_observer,
        },
        // cite: frameworks-base ContentResolver.java#unregisterContentObserver
        MethodSpec {
            name: "unregisterContentObserver",
            proto: "(Landroid/database/ContentObserver;)V",
            handler: unregister_content_observer,
        },
        // cite: frameworks-base ContentResolver.java#query
        MethodSpec {
            name: "query",
            proto: "(Landroid/net/Uri;[Ljava/lang/String;Ljava/lang/String;[Ljava/lang/String;Ljava/lang/String;)Landroid/database/Cursor;",
            handler: query,
        },
        // cite: frameworks-base ContentResolver.java#call
        MethodSpec {
            name: "call",
            proto: "(Landroid/net/Uri;Ljava/lang/String;Ljava/lang/String;Landroid/os/Bundle;)Landroid/os/Bundle;",
            handler: call_provider,
        },
        // cite: frameworks-base ContentResolver.java#applyBatch
        MethodSpec {
            name: "applyBatch",
            proto: "(Ljava/lang/String;Ljava/util/ArrayList;)[Landroid/content/ContentProviderResult;",
            handler: apply_batch,
        },
    ],
},
// cite: frameworks-base ContentProviderOperation.java#ContentProviderOperation, Builder, newInsert, newDelete, withValues, build
FrameworkClassSpec {
    descriptor: "Landroid/content/ContentProviderOperation;",
    superclass: Some("Ljava/lang/Object;"),
    interfaces: &["Landroid/os/Parcelable;"],
    modifiers: ACC_PUBLIC,
    new_instance: None,
    enum_constants: &[],
    static_fields: &[],
    instance_fields: &[],
    methods: &[
        MethodSpec {
            name: "newInsert",
            proto: "(Landroid/net/Uri;)Landroid/content/ContentProviderOperation$Builder;",
            handler: cpo_new_builder,
        },
        MethodSpec {
            name: "newDelete",
            proto: "(Landroid/net/Uri;)Landroid/content/ContentProviderOperation$Builder;",
            handler: cpo_new_builder,
        },
        MethodSpec {
            name: "newUpdate",
            proto: "(Landroid/net/Uri;)Landroid/content/ContentProviderOperation$Builder;",
            handler: cpo_new_builder,
        },
    ],
},
FrameworkClassSpec {
    descriptor: "Landroid/content/ContentProviderOperation$Builder;",
    superclass: Some("Ljava/lang/Object;"),
    interfaces: &[],
    modifiers: ACC_PUBLIC,
    new_instance: None,
    enum_constants: &[],
    static_fields: &[],
    instance_fields: &[],
    methods: &[
        MethodSpec {
            name: "withValues",
            proto: "(Landroid/content/ContentValues;)Landroid/content/ContentProviderOperation$Builder;",
            handler: cpo_builder_return_self,
        },
        MethodSpec {
            name: "withSelection",
            proto: "(Ljava/lang/String;[Ljava/lang/String;)Landroid/content/ContentProviderOperation$Builder;",
            handler: cpo_builder_return_self,
        },
        MethodSpec {
            name: "build",
            proto: "()Landroid/content/ContentProviderOperation;",
            handler: cpo_builder_build,
        },
    ],
}];

fn uri_authority(call: &mut FrameworkCall<'_>, uri: &DexValue) -> Option<String> {
    let invocation = call.invocation()?;
    let bridged = crate::dex_interpreter::DexInvocation {
        kind: invocation.kind,
        range: invocation.range,
        method_index: invocation.method_index,
        argument_registers: Default::default(),
        arguments: smallvec::smallvec![uri.clone()],
    };
    let auth_val = call.vm().uri_component(&bridged, "authority")?;
    call.vm().string_text(&auth_val)
}

// cite: frameworks-base ContentResolver.java#query
fn query(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(args) = call.args() else {
        return Ok(None);
    };
    if args.len() != 6 {
        return Ok(None);
    }
    let uri = args[1].clone();
    let projection = args[2].clone();
    let selection = args[3].clone();
    let selection_args = args[4].clone();
    let sort_order = args[5].clone();
    let Some(authority) = uri_authority(call, &uri) else {
        return Ok(Some(DexExecutionResult::Value(DexValue::Null)));
    };
    let Some(provider) = call.collections().content_providers.get(&authority).cloned() else {
        return Ok(Some(DexExecutionResult::Value(DexValue::Null)));
    };
    let Some(cls) = call.value_class_descriptor(&provider).map(str::to_owned) else {
        return Ok(Some(DexExecutionResult::Value(DexValue::Null)));
    };
    let method = DexMethodId {
        class_descriptor: cls.clone(),
        name: "query".to_owned(),
        proto: DexProto {
            shorty: "LLLLLL".to_owned(),
            return_type: "Landroid/database/Cursor;".to_owned(),
            parameters: vec![
                "Landroid/net/Uri;".to_owned(),
                "[Ljava/lang/String;".to_owned(),
                "Ljava/lang/String;".to_owned(),
                "[Ljava/lang/String;".to_owned(),
                "Ljava/lang/String;".to_owned(),
            ],
        },
    };
    if let Some(resolved) = call
        .vm()
        .resolve_exact_method_in_class_hierarchy(&cls, &method)?
    {
        let dispatch_args = [provider, uri, projection, selection, selection_args, sort_order];
        let result = call
            .vm()
            .execute_method(None, &resolved, Some(&dispatch_args), call.depth() + 1)?;
        return Ok(Some(result));
    }
    Ok(Some(DexExecutionResult::Value(DexValue::Null)))
}

// cite: frameworks-base ContentResolver.java#call
fn call_provider(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(args) = call.args() else {
        return Ok(None);
    };
    if args.len() != 5 {
        return Ok(None);
    }
    let uri = args[1].clone();
    let method_name = args[2].clone();
    let arg = args[3].clone();
    let extras = args[4].clone();
    let Some(authority) = uri_authority(call, &uri) else {
        return Ok(Some(DexExecutionResult::Value(DexValue::Null)));
    };
    let Some(provider) = call.collections().content_providers.get(&authority).cloned() else {
        return Ok(Some(DexExecutionResult::Value(DexValue::Null)));
    };
    let Some(cls) = call.value_class_descriptor(&provider).map(str::to_owned) else {
        return Ok(Some(DexExecutionResult::Value(DexValue::Null)));
    };
    let method = DexMethodId {
        class_descriptor: cls.clone(),
        name: "call".to_owned(),
        proto: DexProto {
            shorty: "LLLL".to_owned(),
            return_type: "Landroid/os/Bundle;".to_owned(),
            parameters: vec![
                "Ljava/lang/String;".to_owned(),
                "Ljava/lang/String;".to_owned(),
                "Landroid/os/Bundle;".to_owned(),
            ],
        },
    };
    if let Some(resolved) = call
        .vm()
        .resolve_exact_method_in_class_hierarchy(&cls, &method)?
    {
        let dispatch_args = [provider, method_name, arg, extras];
        let result = call
            .vm()
            .execute_method(None, &resolved, Some(&dispatch_args), call.depth() + 1)?;
        return Ok(Some(result));
    }
    Ok(Some(DexExecutionResult::Value(DexValue::Null)))
}

// cite: frameworks-base ContentResolver.java#applyBatch
fn apply_batch(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let empty = call.alloc_filled_array("[Landroid/content/ContentProviderResult;", Vec::new());
    Ok(Some(DexExecutionResult::Value(empty)))
}

fn register_content_observer(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(args) = call.args() else {
        return Ok(None);
    };
    if args.len() != 4 {
        return Ok(None);
    }
    if !call.value_is_object_like(&args[0])
        || !call.value_is_object_like(&args[1])
        || !matches!(args[2], DexValue::Int(_))
        || !call.value_is_object_like(&args[3])
    {
        return Ok(None);
    }
    Ok(Some(DexExecutionResult::Void))
}

fn unregister_content_observer(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(args) = call.args() else {
        return Ok(None);
    };
    if args.len() != 2 {
        return Ok(None);
    }
    if !call.value_is_object_like(&args[0]) || !call.value_is_object_like(&args[1]) {
        return Ok(None);
    }
    Ok(Some(DexExecutionResult::Void))
}

// cite: frameworks-base ContentProviderOperation.java#newInsert, newDelete
fn cpo_new_builder(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let builder = call.alloc_object("Landroid/content/ContentProviderOperation$Builder;");
    Ok(Some(DexExecutionResult::Value(builder)))
}

fn cpo_builder_return_self(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(receiver) = call.arg(0) else {
        return Ok(None);
    };
    Ok(Some(DexExecutionResult::Value(receiver.clone())))
}

// cite: frameworks-base ContentProviderOperation.java#Builder.build
fn cpo_builder_build(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let op = call.alloc_object("Landroid/content/ContentProviderOperation;");
    Ok(Some(DexExecutionResult::Value(op)))
}
