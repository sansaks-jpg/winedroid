pub(crate) mod info;
mod meta_data;

use std::rc::Rc;

use crate::dex::DexFieldId;
use crate::dex_interpreter::{DexExecutionResult, DexValue};
use crate::error::Result;
use crate::framework::android::content::intent::component_name_class_field;
use crate::framework::java::lang::throwable::THROWABLE_INIT_METHODS;
use crate::framework::{
    FrameworkCall, FrameworkClassSpec, MethodSpec, StaticFieldSpec, StaticFieldValue, ACC_ABSTRACT,
    ACC_FINAL, ACC_PUBLIC, ACC_STATIC,
};

pub(crate) use info::{build_application_info, build_provider_info};

// cite: frameworks-base PackageManager.java#PackageManager, NameNotFoundException, PackageInfoFlags, GET_META_DATA
pub(crate) const CLASSES: &[FrameworkClassSpec] = &[
    FrameworkClassSpec {
        descriptor: "Landroid/content/pm/PackageManager;",
        superclass: Some("Ljava/lang/Object;"),
        interfaces: &[],
        modifiers: ACC_PUBLIC | ACC_ABSTRACT,
        new_instance: None,
        enum_constants: &[],
        static_fields: &[
            // cite: frameworks-base PackageManager.java#GET_META_DATA, GET_PROVIDERS, GET_SERVICES
            StaticFieldSpec {
                name: "GET_SERVICES",
                type_descriptor: "I",
                value: StaticFieldValue::Int(4),
            },
            StaticFieldSpec {
                name: "GET_PROVIDERS",
                type_descriptor: "I",
                value: StaticFieldValue::Int(8),
            },
            StaticFieldSpec {
                name: "GET_META_DATA",
                type_descriptor: "I",
                value: StaticFieldValue::Int(128),
            },
        ],
        instance_fields: &[],
        methods: &[
            // cite: frameworks-base PackageManager.java#hasSystemFeature
            MethodSpec {
                name: "hasSystemFeature",
                proto: "(Ljava/lang/String;)Z",
                handler: return_zero,
            },
            // cite: frameworks-base PackageManager.java#setComponentEnabledSetting
            MethodSpec {
                name: "setComponentEnabledSetting",
                proto: "(Landroid/content/ComponentName;II)V",
                handler: set_component_enabled_setting,
            },
            // cite: frameworks-base ApplicationPackageManager.java#checkPermission
            MethodSpec {
                name: "checkPermission",
                proto: "(Ljava/lang/String;Ljava/lang/String;)I",
                handler: check_permission,
            },
            // cite: frameworks-base PackageManager.java#getActivityInfo
            MethodSpec {
                name: "getActivityInfo",
                proto: "(Landroid/content/ComponentName;I)Landroid/content/pm/ActivityInfo;",
                handler: get_activity_info,
            },
            // cite: frameworks-base PackageManager.java#getServiceInfo
            MethodSpec {
                name: "getServiceInfo",
                proto: "(Landroid/content/ComponentName;I)Landroid/content/pm/ServiceInfo;",
                handler: get_service_info,
            },
            // cite: frameworks-base PackageManager.java#getProviderInfo
            MethodSpec {
                name: "getProviderInfo",
                proto: "(Landroid/content/ComponentName;I)Landroid/content/pm/ProviderInfo;",
                handler: get_provider_info,
            },
            // cite: frameworks-base PackageManager.java#getApplicationInfo
            MethodSpec {
                name: "getApplicationInfo",
                proto: "(Ljava/lang/String;I)Landroid/content/pm/ApplicationInfo;",
                handler: get_application_info,
            },
            // cite: frameworks-base PackageManager.java#resolveActivity
            MethodSpec {
                name: "resolveActivity",
                proto: "(Landroid/content/Intent;I)Landroid/content/pm/ResolveInfo;",
                handler: resolve_activity,
            },
            // cite: frameworks-base PackageManager.java#resolveService
            MethodSpec {
                name: "resolveService",
                proto: "(Landroid/content/Intent;I)Landroid/content/pm/ResolveInfo;",
                handler: resolve_activity,
            },
            // cite: frameworks-base PackageManager.java#queryIntentServices, queryIntentActivities, queryBroadcastReceivers
            MethodSpec {
                name: "queryIntentServices",
                proto: "(Landroid/content/Intent;I)Ljava/util/List;",
                handler: query_empty_list,
            },
            MethodSpec {
                name: "queryIntentActivities",
                proto: "(Landroid/content/Intent;I)Ljava/util/List;",
                handler: query_empty_list,
            },
            MethodSpec {
                name: "queryBroadcastReceivers",
                proto: "(Landroid/content/Intent;I)Ljava/util/List;",
                handler: query_empty_list,
            },
            // cite: frameworks-base PackageManager.java#getPackageInfo
            MethodSpec {
                name: "getPackageInfo",
                proto: "(Ljava/lang/String;I)Landroid/content/pm/PackageInfo;",
                handler: get_package_info,
            },
            // cite: frameworks-base PackageManager.java#getUserBadgedLabel
            MethodSpec {
                name: "getUserBadgedLabel",
                proto: "(Ljava/lang/CharSequence;Landroid/os/UserHandle;)Ljava/lang/CharSequence;",
                handler: get_user_badged_label,
            },
            // cite: frameworks-base PackageManager.java#getPackageInstaller
            MethodSpec {
                name: "getPackageInstaller",
                proto: "()Landroid/content/pm/PackageInstaller;",
                handler: get_package_installer,
            },
            MethodSpec {
                name: "getPackageInfo",
                proto: "(Ljava/lang/String;Landroid/content/pm/PackageManager$PackageInfoFlags;)Landroid/content/pm/PackageInfo;",
                handler: get_package_info,
            },
            // cite: frameworks-base PackageManager.java#getInstallerPackageName
            MethodSpec {
                name: "getInstallerPackageName",
                proto: "(Ljava/lang/String;)Ljava/lang/String;",
                handler: return_null,
            },
            // cite: frameworks-base PackageManager.java#getApplicationLabel
            MethodSpec {
                name: "getApplicationLabel",
                proto: "(Landroid/content/pm/ApplicationInfo;)Ljava/lang/CharSequence;",
                handler: get_application_label,
            },
            // cite: frameworks-base PackageManager.java#isSafeMode
            MethodSpec {
                name: "isSafeMode",
                proto: "()Z",
                handler: return_zero,
            },
            // cite: frameworks-base PackageManager.java#getInstalledPackages
            MethodSpec {
                name: "getInstalledPackages",
                proto: "(I)Ljava/util/List;",
                handler: get_installed_packages,
            },
        ],
    },
    // cite: frameworks-base LauncherApps.java#LauncherApps, registerCallback, unregisterCallback, getActivityList, hasShortcutHostPermission
    FrameworkClassSpec {
        descriptor: "Landroid/content/pm/LauncherApps;",
        superclass: Some("Ljava/lang/Object;"),
        interfaces: &[],
        modifiers: ACC_PUBLIC,
        new_instance: None,
        enum_constants: &[],
        static_fields: &[],
        instance_fields: &[],
        methods: &[
            MethodSpec {
                name: "registerCallback",
                proto: "(Landroid/content/pm/LauncherApps$Callback;)V",
                handler: noop_void,
            },
            MethodSpec {
                name: "registerCallback",
                proto: "(Landroid/content/pm/LauncherApps$Callback;Landroid/os/Handler;)V",
                handler: noop_void,
            },
            MethodSpec {
                name: "unregisterCallback",
                proto: "(Landroid/content/pm/LauncherApps$Callback;)V",
                handler: noop_void,
            },
            MethodSpec {
                name: "getActivityList",
                proto: "(Ljava/lang/String;Landroid/os/UserHandle;)Ljava/util/List;",
                handler: launcher_apps_get_activity_list,
            },
            MethodSpec {
                name: "hasShortcutHostPermission",
                proto: "()Z",
                handler: return_zero,
            },
            // cite: frameworks-base LauncherApps.java#getShortcuts
            MethodSpec {
                name: "getShortcuts",
                proto: "(Landroid/content/pm/LauncherApps$ShortcutQuery;Landroid/os/UserHandle;)Ljava/util/List;",
                handler: query_empty_list,
            },
        ],
    },
    // cite: frameworks-base LauncherApps.java#ShortcutQuery
    FrameworkClassSpec {
        descriptor: "Landroid/content/pm/LauncherApps$ShortcutQuery;",
        superclass: Some("Ljava/lang/Object;"),
        interfaces: &[],
        modifiers: ACC_PUBLIC | ACC_STATIC,
        new_instance: None,
        enum_constants: &[],
        static_fields: &[],
        instance_fields: &[],
        methods: &[
            MethodSpec {
                name: "<init>",
                proto: "()V",
                handler: noop_void,
            },
            MethodSpec {
                name: "setQueryFlags",
                proto: "(I)Landroid/content/pm/LauncherApps$ShortcutQuery;",
                handler: return_self,
            },
        ],
    },
    // cite: frameworks-base PackageInstaller.java#PackageInstaller, SessionCallback, registerSessionCallback, getAllSessions
    FrameworkClassSpec {
        descriptor: "Landroid/content/pm/PackageInstaller;",
        superclass: Some("Ljava/lang/Object;"),
        interfaces: &[],
        modifiers: ACC_PUBLIC,
        new_instance: None,
        enum_constants: &[],
        static_fields: &[],
        instance_fields: &[],
        methods: &[
            MethodSpec {
                name: "registerSessionCallback",
                proto: "(Landroid/content/pm/PackageInstaller$SessionCallback;Landroid/os/Handler;)V",
                handler: noop_void,
            },
            MethodSpec {
                name: "registerSessionCallback",
                proto: "(Landroid/content/pm/PackageInstaller$SessionCallback;)V",
                handler: noop_void,
            },
            MethodSpec {
                name: "unregisterSessionCallback",
                proto: "(Landroid/content/pm/PackageInstaller$SessionCallback;)V",
                handler: noop_void,
            },
            MethodSpec {
                name: "getAllSessions",
                proto: "()Ljava/util/List;",
                handler: query_empty_list,
            },
        ],
    },
    FrameworkClassSpec {
        descriptor: "Landroid/content/pm/PackageInstaller$SessionCallback;",
        superclass: Some("Ljava/lang/Object;"),
        interfaces: &[],
        modifiers: ACC_PUBLIC | ACC_STATIC | ACC_ABSTRACT,
        new_instance: None,
        enum_constants: &[],
        static_fields: &[],
        instance_fields: &[],
        methods: &[MethodSpec {
            name: "<init>",
            proto: "()V",
            handler: noop_void,
        }],
    },
    // cite: frameworks-base LauncherActivityInfo.java#LauncherActivityInfo, getComponentName, getApplicationInfo, getLabel, getUser, getFirstInstallTime, getBadgedIcon, getIcon
    FrameworkClassSpec {
        descriptor: "Landroid/content/pm/LauncherActivityInfo;",
        superclass: Some("Ljava/lang/Object;"),
        interfaces: &[],
        modifiers: ACC_PUBLIC,
        new_instance: None,
        enum_constants: &[],
        static_fields: &[],
        instance_fields: &[],
        methods: &[
            MethodSpec {
                name: "getComponentName",
                proto: "()Landroid/content/ComponentName;",
                handler: launcher_activity_info_get_component_name,
            },
            MethodSpec {
                name: "getApplicationInfo",
                proto: "()Landroid/content/pm/ApplicationInfo;",
                handler: launcher_activity_info_get_application_info,
            },
            MethodSpec {
                name: "getLabel",
                proto: "()Ljava/lang/CharSequence;",
                handler: launcher_activity_info_get_label,
            },
            MethodSpec {
                name: "getUser",
                proto: "()Landroid/os/UserHandle;",
                handler: launcher_activity_info_get_user,
            },
            MethodSpec {
                name: "getFirstInstallTime",
                proto: "()J",
                handler: return_zero_long,
            },
            MethodSpec {
                name: "getBadgedIcon",
                proto: "(I)Landroid/graphics/drawable/Drawable;",
                handler: launcher_activity_info_get_icon,
            },
            MethodSpec {
                name: "getIcon",
                proto: "(I)Landroid/graphics/drawable/Drawable;",
                handler: launcher_activity_info_get_icon,
            },
        ],
    },
    // cite: frameworks-base LauncherApps.java#Callback
    FrameworkClassSpec {
        descriptor: "Landroid/content/pm/LauncherApps$Callback;",
        superclass: Some("Ljava/lang/Object;"),
        interfaces: &[],
        modifiers: ACC_PUBLIC | ACC_STATIC | ACC_ABSTRACT,
        new_instance: None,
        enum_constants: &[],
        static_fields: &[],
        instance_fields: &[],
        methods: &[MethodSpec {
            name: "<init>",
            proto: "()V",
            handler: noop_void,
        }],
    },
    FrameworkClassSpec {
        descriptor: "Landroid/content/pm/PackageManager$NameNotFoundException;",
        superclass: Some("Landroid/util/AndroidException;"),
        interfaces: &[],
        modifiers: ACC_PUBLIC | ACC_STATIC,
        new_instance: None,
        enum_constants: &[],
        static_fields: &[],
        instance_fields: &[],
        methods: THROWABLE_INIT_METHODS,
    },
    // cite: frameworks-base PackageManager.java#PackageInfoFlags, of
    FrameworkClassSpec {
        descriptor: "Landroid/content/pm/PackageManager$PackageInfoFlags;",
        superclass: Some("Ljava/lang/Object;"),
        interfaces: &[],
        modifiers: ACC_PUBLIC | ACC_STATIC | ACC_FINAL,
        new_instance: None,
        enum_constants: &[],
        static_fields: &[],
        instance_fields: &[],
        methods: &[MethodSpec {
            name: "of",
            proto: "(J)Landroid/content/pm/PackageManager$PackageInfoFlags;",
            handler: package_info_flags_of,
        }],
    },
];

fn return_zero(_call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    Ok(Some(DexExecutionResult::Int(0)))
}

fn check_permission(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .package_manager_check_permission(invocation)
        .map(DexExecutionResult::Int))
}

fn get_activity_info(_call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    Ok(Some(DexExecutionResult::Value(DexValue::Reference(
        Rc::from("Landroid/content/pm/ActivityInfo;.bootstrap"),
    ))))
}

// cite: frameworks-base PackageManager.java#getServiceInfo, GET_META_DATA
fn get_service_info(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some([_pm, component, DexValue::Int(flags)]) = call.args() else {
        return Ok(None);
    };
    let include_meta_data = (*flags & 128) != 0;
    let class_name = call
        .read_field(component, &component_name_class_field())
        .and_then(|value| call.vm().string_text(&value));
    let Some(class_name) = class_name else {
        let ex = call.alloc_object("Landroid/content/pm/PackageManager$NameNotFoundException;");
        return Ok(Some(DexExecutionResult::Throw(ex)));
    };
    let matched = call
        .vm()
        .manifest_services()
        .iter()
        .find(|service| service.name == class_name)
        .cloned();
    let Some(service) = matched else {
        let ex = call.alloc_object("Landroid/content/pm/PackageManager$NameNotFoundException;");
        return Ok(Some(DexExecutionResult::Throw(ex)));
    };
    let info = call.alloc_object("Landroid/content/pm/ServiceInfo;");
    info::write_package_item_fields(
        call.vm(),
        &info,
        &service.name,
        &service.meta_data,
        include_meta_data,
    );
    Ok(Some(DexExecutionResult::Value(info)))
}

// cite: frameworks-base PackageManager.java#getProviderInfo, GET_META_DATA
fn get_provider_info(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some([_pm, component, DexValue::Int(flags)]) = call.args() else {
        return Ok(None);
    };
    let include_meta_data = (*flags & 128) != 0;
    let class_name = call
        .read_field(component, &component_name_class_field())
        .and_then(|value| call.vm().string_text(&value));
    let Some(class_name) = class_name else {
        let ex = call.alloc_object("Landroid/content/pm/PackageManager$NameNotFoundException;");
        return Ok(Some(DexExecutionResult::Throw(ex)));
    };
    let matched = call
        .vm()
        .manifest_providers()
        .iter()
        .find(|provider| provider.name == class_name)
        .cloned();
    let Some(provider) = matched else {
        let ex = call.alloc_object("Landroid/content/pm/PackageManager$NameNotFoundException;");
        return Ok(Some(DexExecutionResult::Throw(ex)));
    };
    let info = build_provider_info(call.vm(), &provider);
    if !include_meta_data {
        call.vm().write_stored_instance_field(
            &info,
            &DexFieldId {
                class_descriptor: "Landroid/content/pm/PackageItemInfo;".to_owned(),
                name: "metaData".to_owned(),
                type_descriptor: "Landroid/os/Bundle;".to_owned(),
            },
            DexValue::Null,
        );
    }
    Ok(Some(DexExecutionResult::Value(info)))
}

// cite: frameworks-base PackageManager.java#getApplicationInfo, GET_META_DATA
fn get_application_info(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some([_pm, pkg_arg, DexValue::Int(flags)]) = call.args() else {
        return Ok(None);
    };
    let include_meta_data = (*flags & 128) != 0;
    let Some(pkg_name) = call.vm().string_text(pkg_arg) else {
        let ex = call.alloc_object("Landroid/content/pm/PackageManager$NameNotFoundException;");
        return Ok(Some(DexExecutionResult::Throw(ex)));
    };
    if call.vm().package_name() != Some(pkg_name.as_str()) {
        let ex = call.alloc_object("Landroid/content/pm/PackageManager$NameNotFoundException;");
        return Ok(Some(DexExecutionResult::Throw(ex)));
    }
    let info = build_application_info(call.vm(), include_meta_data);
    Ok(Some(DexExecutionResult::Value(info)))
}

// cite: frameworks-base PackageManager.java#resolveActivity
fn resolve_activity(_call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    Ok(Some(DexExecutionResult::Value(DexValue::Null)))
}

// cite: frameworks-base PackageManager.java#getPackageInfo
fn get_package_info(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(pkg_arg) = call.arg(1) else {
        return Ok(None);
    };
    let Some(pkg_name) = call.vm().string_text(pkg_arg) else {
        let ex = call.alloc_object("Landroid/content/pm/PackageManager$NameNotFoundException;");
        return Ok(Some(DexExecutionResult::Throw(ex)));
    };
    if call.vm().package_name() == Some(pkg_name.as_str()) {
        let info = call.alloc_object("Landroid/content/pm/PackageInfo;");
        let app_info = build_application_info(call.vm(), true);
        call.write_field(
            &info,
            &DexFieldId {
                class_descriptor: "Landroid/content/pm/PackageInfo;".to_owned(),
                name: "applicationInfo".to_owned(),
                type_descriptor: "Landroid/content/pm/ApplicationInfo;".to_owned(),
            },
            app_info,
        );
        return Ok(Some(DexExecutionResult::Value(info)));
    }
    let ex = call.alloc_object("Landroid/content/pm/PackageManager$NameNotFoundException;");
    Ok(Some(DexExecutionResult::Throw(ex)))
}

fn return_null(_call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    Ok(Some(DexExecutionResult::Value(DexValue::Null)))
}

fn query_empty_list(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let list = call.alloc_object("Ljava/util/ArrayList;");
    let key = call.value_identity_key(&list);
    call.collections_mut().list_entries.insert(key, Vec::new());
    Ok(Some(DexExecutionResult::Value(list)))
}

// cite: frameworks-base PackageManager.java#getApplicationLabel
fn get_application_label(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let label = call.vm().bootstrap_process_name();
    Ok(Some(DexExecutionResult::Value(DexValue::String(Rc::from(
        label,
    )))))
}

// cite: frameworks-base PackageManager.java#PackageInfoFlags, of
fn package_info_flags_of(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let flags = call.alloc_object("Landroid/content/pm/PackageManager$PackageInfoFlags;");
    Ok(Some(DexExecutionResult::Value(flags)))
}

fn noop_void(_call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    Ok(Some(DexExecutionResult::Void))
}

fn return_zero_long(_call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    Ok(Some(DexExecutionResult::Value(DexValue::Long(0))))
}

// cite: frameworks-base PackageManager.java#getInstalledPackages
fn get_installed_packages(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let list = call.alloc_object("Ljava/util/ArrayList;");
    let mut items = Vec::new();
    if let Ok(prefix) = crate::prefix::WinedroidPrefix::default() {
        if let Ok(installed) = crate::install::list_installed(&prefix) {
            for pkg in installed {
                let info = call.alloc_object("Landroid/content/pm/PackageInfo;");
                call.write_field(
                    &info,
                    &DexFieldId {
                        class_descriptor: "Landroid/content/pm/PackageInfo;".to_owned(),
                        name: "packageName".to_owned(),
                        type_descriptor: "Ljava/lang/String;".to_owned(),
                    },
                    DexValue::String(Rc::from(pkg.package_name.as_str())),
                );
                if let Some(ver) = &pkg.version_name {
                    call.write_field(
                        &info,
                        &DexFieldId {
                            class_descriptor: "Landroid/content/pm/PackageInfo;".to_owned(),
                            name: "versionName".to_owned(),
                            type_descriptor: "Ljava/lang/String;".to_owned(),
                        },
                        DexValue::String(Rc::from(ver.as_str())),
                    );
                }
                let app_info = call.alloc_object("Landroid/content/pm/ApplicationInfo;");
                call.write_field(
                    &app_info,
                    &DexFieldId {
                        class_descriptor: "Landroid/content/pm/PackageItemInfo;".to_owned(),
                        name: "packageName".to_owned(),
                        type_descriptor: "Ljava/lang/String;".to_owned(),
                    },
                    DexValue::String(Rc::from(pkg.package_name.as_str())),
                );
                call.write_field(
                    &info,
                    &DexFieldId {
                        class_descriptor: "Landroid/content/pm/PackageInfo;".to_owned(),
                        name: "applicationInfo".to_owned(),
                        type_descriptor: "Landroid/content/pm/ApplicationInfo;".to_owned(),
                    },
                    app_info,
                );
                items.push(info);
            }
        }
    }
    let list_key = call.value_identity_key(&list);
    call.collections_mut().list_entries.insert(list_key, items);
    Ok(Some(DexExecutionResult::Value(list)))
}

// cite: frameworks-base LauncherApps.java#getActivityList
fn launcher_apps_get_activity_list(
    call: &mut FrameworkCall<'_>,
) -> Result<Option<DexExecutionResult>> {
    let filter_pkg = match call.arg(1) {
        Some(DexValue::String(s)) => Some(s.as_ref().to_owned()),
        _ => None,
    };
    let user = call
        .arg(2)
        .cloned()
        .unwrap_or_else(|| DexValue::Reference(Rc::from("Landroid/os/UserHandle;:0")));
    let list = call.alloc_object("Ljava/util/ArrayList;");
    let mut items = Vec::new();
    if let Ok(prefix) = crate::prefix::WinedroidPrefix::default() {
        if let Ok(installed) = crate::install::list_installed(&prefix) {
            for pkg in installed {
                if let Some(ref wanted) = filter_pkg {
                    if &pkg.package_name != wanted {
                        continue;
                    }
                }
                if pkg.launch_activity.is_empty() {
                    continue;
                }
                let entry = call.alloc_object("Landroid/content/pm/LauncherActivityInfo;");
                let component = call.alloc_object("Landroid/content/ComponentName;");
                call.write_field(
                    &component,
                    &crate::framework::android::content::intent::component_name_package_field(),
                    DexValue::String(Rc::from(pkg.package_name.as_str())),
                );
                call.write_field(
                    &component,
                    &component_name_class_field(),
                    DexValue::String(Rc::from(pkg.launch_activity.as_str())),
                );
                let app_info = call.alloc_object("Landroid/content/pm/ApplicationInfo;");
                call.write_field(
                    &app_info,
                    &DexFieldId {
                        class_descriptor: "Landroid/content/pm/PackageItemInfo;".to_owned(),
                        name: "packageName".to_owned(),
                        type_descriptor: "Ljava/lang/String;".to_owned(),
                    },
                    DexValue::String(Rc::from(pkg.package_name.as_str())),
                );
                let label = pkg
                    .package_name
                    .rsplit('.')
                    .next()
                    .unwrap_or(&pkg.package_name)
                    .to_owned();
                call.write_field(
                    &entry,
                    &DexFieldId {
                        class_descriptor: "Landroid/content/pm/LauncherActivityInfo;".to_owned(),
                        name: "mComponentName".to_owned(),
                        type_descriptor: "Landroid/content/ComponentName;".to_owned(),
                    },
                    component,
                );
                call.write_field(
                    &entry,
                    &DexFieldId {
                        class_descriptor: "Landroid/content/pm/LauncherActivityInfo;".to_owned(),
                        name: "mApplicationInfo".to_owned(),
                        type_descriptor: "Landroid/content/pm/ApplicationInfo;".to_owned(),
                    },
                    app_info,
                );
                call.write_field(
                    &entry,
                    &DexFieldId {
                        class_descriptor: "Landroid/content/pm/LauncherActivityInfo;".to_owned(),
                        name: "mLabel".to_owned(),
                        type_descriptor: "Ljava/lang/CharSequence;".to_owned(),
                    },
                    DexValue::String(Rc::from(label)),
                );
                call.write_field(
                    &entry,
                    &DexFieldId {
                        class_descriptor: "Landroid/content/pm/LauncherActivityInfo;".to_owned(),
                        name: "mUser".to_owned(),
                        type_descriptor: "Landroid/os/UserHandle;".to_owned(),
                    },
                    user.clone(),
                );
                items.push(entry);
            }
        }
    }
    let list_key = call.value_identity_key(&list);
    call.collections_mut().list_entries.insert(list_key, items);
    Ok(Some(DexExecutionResult::Value(list)))
}

// cite: frameworks-base LauncherActivityInfo.java#getComponentName
fn launcher_activity_info_get_component_name(
    call: &mut FrameworkCall<'_>,
) -> Result<Option<DexExecutionResult>> {
    let Some(receiver) = call.arg(0) else {
        return Ok(None);
    };
    let val = call
        .read_field(
            receiver,
            &DexFieldId {
                class_descriptor: "Landroid/content/pm/LauncherActivityInfo;".to_owned(),
                name: "mComponentName".to_owned(),
                type_descriptor: "Landroid/content/ComponentName;".to_owned(),
            },
        )
        .unwrap_or(DexValue::Null);
    Ok(Some(DexExecutionResult::Value(val)))
}

// cite: frameworks-base LauncherActivityInfo.java#getApplicationInfo
fn launcher_activity_info_get_application_info(
    call: &mut FrameworkCall<'_>,
) -> Result<Option<DexExecutionResult>> {
    let Some(receiver) = call.arg(0) else {
        return Ok(None);
    };
    let val = call
        .read_field(
            receiver,
            &DexFieldId {
                class_descriptor: "Landroid/content/pm/LauncherActivityInfo;".to_owned(),
                name: "mApplicationInfo".to_owned(),
                type_descriptor: "Landroid/content/pm/ApplicationInfo;".to_owned(),
            },
        )
        .unwrap_or(DexValue::Null);
    Ok(Some(DexExecutionResult::Value(val)))
}

// cite: frameworks-base LauncherActivityInfo.java#getLabel
fn launcher_activity_info_get_label(
    call: &mut FrameworkCall<'_>,
) -> Result<Option<DexExecutionResult>> {
    let Some(receiver) = call.arg(0) else {
        return Ok(None);
    };
    let val = call
        .read_field(
            receiver,
            &DexFieldId {
                class_descriptor: "Landroid/content/pm/LauncherActivityInfo;".to_owned(),
                name: "mLabel".to_owned(),
                type_descriptor: "Ljava/lang/CharSequence;".to_owned(),
            },
        )
        .unwrap_or(DexValue::Null);
    Ok(Some(DexExecutionResult::Value(val)))
}

// cite: frameworks-base LauncherActivityInfo.java#getUser
fn launcher_activity_info_get_user(
    call: &mut FrameworkCall<'_>,
) -> Result<Option<DexExecutionResult>> {
    let Some(receiver) = call.arg(0) else {
        return Ok(None);
    };
    let val = call
        .read_field(
            receiver,
            &DexFieldId {
                class_descriptor: "Landroid/content/pm/LauncherActivityInfo;".to_owned(),
                name: "mUser".to_owned(),
                type_descriptor: "Landroid/os/UserHandle;".to_owned(),
            },
        )
        .unwrap_or_else(|| DexValue::Reference(Rc::from("Landroid/os/UserHandle;:0")));
    Ok(Some(DexExecutionResult::Value(val)))
}

// cite: frameworks-base LauncherActivityInfo.java#getBadgedIcon, getIcon
fn launcher_activity_info_get_icon(
    call: &mut FrameworkCall<'_>,
) -> Result<Option<DexExecutionResult>> {
    let drawable = call.alloc_object("Landroid/graphics/drawable/ColorDrawable;");
    Ok(Some(DexExecutionResult::Value(drawable)))
}

// cite: frameworks-base PackageManager.java#getUserBadgedLabel
fn get_user_badged_label(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(label) = call.arg(1) else {
        return Ok(None);
    };
    Ok(Some(DexExecutionResult::Value(label.clone())))
}

// cite: frameworks-base PackageManager.java#getPackageInstaller
fn get_package_installer(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let installer = call.alloc_object("Landroid/content/pm/PackageInstaller;");
    Ok(Some(DexExecutionResult::Value(installer)))
}

fn return_self(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(receiver) = call.arg(0) else {
        return Ok(None);
    };
    Ok(Some(DexExecutionResult::Value(receiver.clone())))
}

fn set_component_enabled_setting(_call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    Ok(Some(DexExecutionResult::Void))
}
