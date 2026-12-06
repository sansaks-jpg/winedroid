use crate::dex_interpreter::{DexExecutionResult, DexValue};
use crate::error::Result;
use crate::framework::{FrameworkCall, FrameworkClassSpec, MethodSpec, ACC_PUBLIC};

// cite: frameworks-base ContextImpl.java#ContextImpl
// cite: frameworks-base AppOpsManager.java#AppOpsManager
// cite: frameworks-base UiModeManager.java#UiModeManager
pub(crate) const CLASSES: &[FrameworkClassSpec] = &[
    FrameworkClassSpec {
        descriptor: "Landroid/app/ContextImpl;",
        superclass: Some("Landroid/content/Context;"),
        interfaces: &[],
        modifiers: 0,
        new_instance: None,
        enum_constants: &[],
        static_fields: &[],
        instance_fields: &[],
        methods: &[],
    },
    // cite: frameworks-base WallpaperManager.java#WallpaperManager, getInstance
    FrameworkClassSpec {
        descriptor: "Landroid/app/WallpaperManager;",
        superclass: Some("Ljava/lang/Object;"),
        interfaces: &[],
        modifiers: ACC_PUBLIC,
        new_instance: None,
        enum_constants: &[],
        static_fields: &[],
        instance_fields: &[],
        methods: &[
            MethodSpec {
                name: "getInstance",
                proto: "(Landroid/content/Context;)Landroid/app/WallpaperManager;",
                handler: wallpaper_manager_get_instance,
            },
            // cite: frameworks-base WallpaperManager.java#getWallpaperInfo, getWallpaperId, getDesiredMinimumWidth, suggestDesiredDimensions
            MethodSpec {
                name: "getWallpaperInfo",
                proto: "()Landroid/app/WallpaperInfo;",
                handler: return_null,
            },
            MethodSpec {
                name: "getWallpaperId",
                proto: "(I)I",
                handler: return_neg_one,
            },
            MethodSpec {
                name: "getDesiredMinimumWidth",
                proto: "()I",
                handler: return_zero,
            },
            MethodSpec {
                name: "suggestDesiredDimensions",
                proto: "(II)V",
                handler: noop_void,
            },
        ],
    },
    FrameworkClassSpec {
        descriptor: "Landroid/app/AppOpsManager;",
        superclass: Some("Ljava/lang/Object;"),
        interfaces: &[],
        modifiers: ACC_PUBLIC,
        new_instance: None,
        enum_constants: &[],
        static_fields: &[],
        instance_fields: &[],
        methods: &[
            // cite: frameworks-base AppOpsManager.java#permissionToOp, checkPackage
            MethodSpec {
                name: "permissionToOp",
                proto: "(Ljava/lang/String;)Ljava/lang/String;",
                handler: return_null,
            },
            MethodSpec {
                name: "checkPackage",
                proto: "(ILjava/lang/String;)V",
                handler: noop_void,
            },
        ],
    },
    FrameworkClassSpec {
        descriptor: "Landroid/app/UiModeManager;",
        superclass: Some("Ljava/lang/Object;"),
        interfaces: &[],
        modifiers: ACC_PUBLIC,
        new_instance: None,
        enum_constants: &[],
        static_fields: &[],
        instance_fields: &[],
        methods: &[
            // cite: frameworks-base UiModeManager.java#getCurrentModeType, getNightMode
            MethodSpec {
                name: "getCurrentModeType",
                proto: "()I",
                handler: return_one,
            },
            MethodSpec {
                name: "getNightMode",
                proto: "()I",
                handler: return_one,
            },
        ],
    },
    // cite: frameworks-base AlarmManager.java#AlarmManager, set, setRepeating, setInexactRepeating, setExact, cancel
    FrameworkClassSpec {
        descriptor: "Landroid/app/AlarmManager;",
        superclass: Some("Ljava/lang/Object;"),
        interfaces: &[],
        modifiers: ACC_PUBLIC,
        new_instance: None,
        enum_constants: &[],
        static_fields: &[],
        instance_fields: &[],
        methods: &[
            MethodSpec {
                name: "set",
                proto: "(IJLandroid/app/PendingIntent;)V",
                handler: noop_void,
            },
            MethodSpec {
                name: "setExact",
                proto: "(IJLandroid/app/PendingIntent;)V",
                handler: noop_void,
            },
            MethodSpec {
                name: "setRepeating",
                proto: "(IJJLandroid/app/PendingIntent;)V",
                handler: noop_void,
            },
            MethodSpec {
                name: "setInexactRepeating",
                proto: "(IJJLandroid/app/PendingIntent;)V",
                handler: noop_void,
            },
            MethodSpec {
                name: "cancel",
                proto: "(Landroid/app/PendingIntent;)V",
                handler: noop_void,
            },
        ],
    },
    // cite: frameworks-base ActivityManager.java#ActivityManager, getMemoryInfo, getMemoryClass, getLargeMemoryClass, isLowRamDevice, getRunningAppProcesses, getRunningServices, getDeviceConfigurationInfo
    FrameworkClassSpec {
        descriptor: "Landroid/app/ActivityManager;",
        superclass: Some("Ljava/lang/Object;"),
        interfaces: &[],
        modifiers: ACC_PUBLIC,
        new_instance: None,
        enum_constants: &[],
        static_fields: &[],
        instance_fields: &[],
        methods: &[
            MethodSpec {
                name: "getMemoryInfo",
                proto: "(Landroid/app/ActivityManager$MemoryInfo;)V",
                handler: noop_void,
            },
            MethodSpec {
                name: "getMemoryClass",
                proto: "()I",
                handler: return_memory_class,
            },
            MethodSpec {
                name: "getLargeMemoryClass",
                proto: "()I",
                handler: return_large_memory_class,
            },
            MethodSpec {
                name: "isLowRamDevice",
                proto: "()Z",
                handler: return_zero,
            },
            MethodSpec {
                name: "getRunningAppProcesses",
                proto: "()Ljava/util/List;",
                handler: return_empty_list,
            },
            MethodSpec {
                name: "getRunningServices",
                proto: "(I)Ljava/util/List;",
                handler: return_empty_list,
            },
            MethodSpec {
                name: "getDeviceConfigurationInfo",
                proto: "()Landroid/content/pm/ConfigurationInfo;",
                handler: get_device_configuration_info,
            },
        ],
    },
    // cite: frameworks-base ConfigurationInfo.java#ConfigurationInfo, reqGlEsVersion
    FrameworkClassSpec {
        descriptor: "Landroid/content/pm/ConfigurationInfo;",
        superclass: Some("Ljava/lang/Object;"),
        interfaces: &["Landroid/os/Parcelable;"],
        modifiers: ACC_PUBLIC,
        new_instance: None,
        enum_constants: &[],
        static_fields: &[],
        instance_fields: &[],
        methods: &[],
    },
    // cite: frameworks-base NotificationManager.java#NotificationManager, notify, cancel, cancelAll
    FrameworkClassSpec {
        descriptor: "Landroid/app/NotificationManager;",
        superclass: Some("Ljava/lang/Object;"),
        interfaces: &[],
        modifiers: ACC_PUBLIC,
        new_instance: None,
        enum_constants: &[],
        static_fields: &[],
        instance_fields: &[],
        methods: &[
            MethodSpec {
                name: "notify",
                proto: "(ILandroid/app/Notification;)V",
                handler: noop_void,
            },
            MethodSpec {
                name: "notify",
                proto: "(Ljava/lang/String;ILandroid/app/Notification;)V",
                handler: noop_void,
            },
            MethodSpec {
                name: "cancel",
                proto: "(I)V",
                handler: noop_void,
            },
            MethodSpec {
                name: "cancel",
                proto: "(Ljava/lang/String;I)V",
                handler: noop_void,
            },
            MethodSpec {
                name: "cancelAll",
                proto: "()V",
                handler: noop_void,
            },
        ],
    },
    // cite: frameworks-base KeyguardManager.java#KeyguardManager, inKeyguardRestrictedInputMode, isKeyguardLocked
    FrameworkClassSpec {
        descriptor: "Landroid/app/KeyguardManager;",
        superclass: Some("Ljava/lang/Object;"),
        interfaces: &[],
        modifiers: ACC_PUBLIC,
        new_instance: None,
        enum_constants: &[],
        static_fields: &[],
        instance_fields: &[],
        methods: &[
            MethodSpec {
                name: "inKeyguardRestrictedInputMode",
                proto: "()Z",
                handler: return_zero,
            },
            MethodSpec {
                name: "isKeyguardLocked",
                proto: "()Z",
                handler: return_zero,
            },
        ],
    },
    // cite: frameworks-base PendingIntent.java#PendingIntent, getActivity, getBroadcast, getService, cancel
    FrameworkClassSpec {
        descriptor: "Landroid/app/PendingIntent;",
        superclass: Some("Ljava/lang/Object;"),
        interfaces: &["Landroid/os/Parcelable;"],
        modifiers: ACC_PUBLIC,
        new_instance: None,
        enum_constants: &[],
        static_fields: &[],
        instance_fields: &[],
        methods: &[
            MethodSpec {
                name: "getActivity",
                proto: "(Landroid/content/Context;ILandroid/content/Intent;I)Landroid/app/PendingIntent;",
                handler: allocate_pending_intent,
            },
            MethodSpec {
                name: "getBroadcast",
                proto: "(Landroid/content/Context;ILandroid/content/Intent;I)Landroid/app/PendingIntent;",
                handler: allocate_pending_intent,
            },
            MethodSpec {
                name: "getService",
                proto: "(Landroid/content/Context;ILandroid/content/Intent;I)Landroid/app/PendingIntent;",
                handler: allocate_pending_intent,
            },
            MethodSpec {
                name: "cancel",
                proto: "()V",
                handler: noop_void,
            },
        ],
    },
    // cite: frameworks-base AccountManager.java#AccountManager, get, getAccounts, getAccountsByType
    FrameworkClassSpec {
        descriptor: "Landroid/accounts/AccountManager;",
        superclass: Some("Ljava/lang/Object;"),
        interfaces: &[],
        modifiers: ACC_PUBLIC,
        new_instance: None,
        enum_constants: &[],
        static_fields: &[],
        instance_fields: &[],
        methods: &[
            MethodSpec {
                name: "get",
                proto: "(Landroid/content/Context;)Landroid/accounts/AccountManager;",
                handler: get_account_manager,
            },
            MethodSpec {
                name: "getAccounts",
                proto: "()[Landroid/accounts/Account;",
                handler: empty_accounts,
            },
            MethodSpec {
                name: "getAccountsByType",
                proto: "(Ljava/lang/String;)[Landroid/accounts/Account;",
                handler: empty_accounts,
            },
        ],
    },
    // cite: frameworks-base WifiManager.java#WifiManager
    FrameworkClassSpec {
        descriptor: "Landroid/net/wifi/WifiManager;",
        superclass: Some("Ljava/lang/Object;"),
        interfaces: &[],
        modifiers: ACC_PUBLIC,
        new_instance: None,
        enum_constants: &[],
        static_fields: &[],
        instance_fields: &[],
        methods: &[
            MethodSpec {
                name: "isWifiEnabled",
                proto: "()Z",
                handler: return_one,
            },
            MethodSpec {
                name: "getWifiState",
                proto: "()I",
                handler: return_three,
            },
        ],
    },
    // cite: frameworks-base DownloadManager.java#DownloadManager
    FrameworkClassSpec {
        descriptor: "Landroid/app/DownloadManager;",
        superclass: Some("Ljava/lang/Object;"),
        interfaces: &[],
        modifiers: ACC_PUBLIC,
        new_instance: None,
        enum_constants: &[],
        static_fields: &[],
        instance_fields: &[],
        methods: &[],
    },
];

fn return_three(_call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    Ok(Some(DexExecutionResult::Int(3)))
}

fn get_account_manager(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let mgr = call
        .vm()
        .allocate_object("Landroid/accounts/AccountManager;".to_owned());
    Ok(Some(DexExecutionResult::Value(mgr)))
}

fn empty_accounts(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(arr) = call
        .vm()
        .allocate_array("[Landroid/accounts/Account;".to_owned(), 0)
    else {
        return Ok(None);
    };
    Ok(Some(DexExecutionResult::Value(arr)))
}

fn noop_void(_call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    Ok(Some(DexExecutionResult::Void))
}

fn return_zero(_call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    Ok(Some(DexExecutionResult::Int(0)))
}

fn return_memory_class(_call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    Ok(Some(DexExecutionResult::Int(256)))
}

fn return_large_memory_class(_call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    Ok(Some(DexExecutionResult::Int(512)))
}

fn return_empty_list(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let list = call.vm().allocate_object("Ljava/util/ArrayList;".to_owned());
    Ok(Some(DexExecutionResult::Value(list)))
}

fn get_device_configuration_info(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let info = call
        .vm()
        .allocate_object("Landroid/content/pm/ConfigurationInfo;".to_owned());
    let field = crate::dex::DexFieldId {
        class_descriptor: "Landroid/content/pm/ConfigurationInfo;".to_owned(),
        name: "reqGlEsVersion".to_owned(),
        type_descriptor: "I".to_owned(),
    };
    call.write_field(&info, &field, DexValue::Int(0x0002_0000));
    Ok(Some(DexExecutionResult::Value(info)))
}

fn allocate_pending_intent(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let pi = call
        .vm()
        .allocate_object("Landroid/app/PendingIntent;".to_owned());
    Ok(Some(DexExecutionResult::Value(pi)))
}

fn return_null(_call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    Ok(Some(DexExecutionResult::Value(DexValue::Null)))
}

fn return_one(_call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    Ok(Some(DexExecutionResult::Int(1)))
}

// cite: frameworks-base WallpaperManager.java#getInstance
fn wallpaper_manager_get_instance(
    _call: &mut FrameworkCall<'_>,
) -> Result<Option<DexExecutionResult>> {
    Ok(Some(DexExecutionResult::Value(DexValue::Reference(
        std::rc::Rc::from("Landroid/app/WallpaperManager;:wallpaper"),
    ))))
}

fn return_neg_one(_call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    Ok(Some(DexExecutionResult::Int(-1)))
}
