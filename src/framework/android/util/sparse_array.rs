use crate::dex_interpreter::{DexExecutionResult, DexValue};
use crate::error::Result;
use crate::framework::{FrameworkCall, FrameworkClassSpec, MethodSpec, ACC_PUBLIC};

// cite: frameworks-base SparseArray.java#SparseArray
// cite: frameworks-base LongSparseArray.java#LongSparseArray
// cite: frameworks-base SparseLongArray.java#SparseLongArray
// cite: frameworks-base SparseBooleanArray.java#SparseBooleanArray
// cite: frameworks-base SparseIntArray.java#SparseIntArray
pub(crate) const CLASSES: &[FrameworkClassSpec] = &[
    // cite: frameworks-base LruCache.java#LruCache
    FrameworkClassSpec {
        descriptor: "Landroid/util/LruCache;",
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
                proto: "(I)V",
                handler: lru_cache_init,
            },
            MethodSpec {
                name: "get",
                proto: "(Ljava/lang/Object;)Ljava/lang/Object;",
                handler: lru_cache_get,
            },
            MethodSpec {
                name: "put",
                proto: "(Ljava/lang/Object;Ljava/lang/Object;)Ljava/lang/Object;",
                handler: lru_cache_put,
            },
            MethodSpec {
                name: "remove",
                proto: "(Ljava/lang/Object;)Ljava/lang/Object;",
                handler: lru_cache_remove,
            },
            MethodSpec {
                name: "size",
                proto: "()I",
                handler: lru_cache_size,
            },
            MethodSpec {
                name: "evictAll",
                proto: "()V",
                handler: lru_cache_evict_all,
            },
        ],
    },
    FrameworkClassSpec {
        descriptor: "Landroid/util/LongSparseArray;",
        superclass: Some("Ljava/lang/Object;"),
        interfaces: &["Ljava/lang/Cloneable;"],
        modifiers: ACC_PUBLIC,
        new_instance: None,
        enum_constants: &[],
        static_fields: &[],
        instance_fields: &[],
        methods: &[
            // cite: frameworks-base LongSparseArray.java#LongSparseArray
            MethodSpec {
                name: "<init>",
                proto: "()V",
                handler: long_sparse_init,
            },
            MethodSpec {
                name: "<init>",
                proto: "(I)V",
                handler: long_sparse_init,
            },
            // cite: frameworks-base LongSparseArray.java#size
            MethodSpec {
                name: "size",
                proto: "()I",
                handler: long_sparse_size,
            },
            // cite: frameworks-base LongSparseArray.java#clear
            MethodSpec {
                name: "clear",
                proto: "()V",
                handler: long_sparse_clear,
            },
            // cite: frameworks-base LongSparseArray.java#put, append
            MethodSpec {
                name: "put",
                proto: "(JLjava/lang/Object;)V",
                handler: long_sparse_put,
            },
            MethodSpec {
                name: "append",
                proto: "(JLjava/lang/Object;)V",
                handler: long_sparse_put,
            },
            // cite: frameworks-base LongSparseArray.java#get
            MethodSpec {
                name: "get",
                proto: "(J)Ljava/lang/Object;",
                handler: long_sparse_get,
            },
            MethodSpec {
                name: "get",
                proto: "(JLjava/lang/Object;)Ljava/lang/Object;",
                handler: long_sparse_get_default,
            },
            // cite: frameworks-base LongSparseArray.java#remove, delete
            MethodSpec {
                name: "remove",
                proto: "(J)V",
                handler: long_sparse_remove,
            },
            MethodSpec {
                name: "delete",
                proto: "(J)V",
                handler: long_sparse_remove,
            },
            // cite: frameworks-base LongSparseArray.java#keyAt, valueAt, removeAt, indexOfKey
            MethodSpec {
                name: "keyAt",
                proto: "(I)J",
                handler: long_sparse_key_at,
            },
            MethodSpec {
                name: "valueAt",
                proto: "(I)Ljava/lang/Object;",
                handler: long_sparse_value_at,
            },
            MethodSpec {
                name: "removeAt",
                proto: "(I)V",
                handler: long_sparse_remove_at,
            },
            MethodSpec {
                name: "indexOfKey",
                proto: "(J)I",
                handler: long_sparse_index_of_key,
            },
        ],
    },
    FrameworkClassSpec {
        descriptor: "Landroid/util/SparseArray;",
        superclass: Some("Ljava/lang/Object;"),
        interfaces: &["Ljava/lang/Cloneable;"],
        modifiers: ACC_PUBLIC,
        new_instance: None,
        enum_constants: &[],
        static_fields: &[],
        instance_fields: &[],
        methods: &[
            // cite: frameworks-base SparseArray.java#SparseArray
            MethodSpec {
                name: "<init>",
                proto: "()V",
                handler: init,
            },
            MethodSpec {
                name: "<init>",
                proto: "(I)V",
                handler: init,
            },
            // cite: frameworks-base SparseArray.java#size
            MethodSpec {
                name: "size",
                proto: "()I",
                handler: size,
            },
            // cite: frameworks-base SparseArray.java#put
            MethodSpec {
                name: "put",
                proto: "(ILjava/lang/Object;)V",
                handler: put_object,
            },
            // cite: frameworks-base SparseArray.java#get
            MethodSpec {
                name: "get",
                proto: "(I)Ljava/lang/Object;",
                handler: get_object,
            },
            MethodSpec {
                name: "get",
                proto: "(ILjava/lang/Object;)Ljava/lang/Object;",
                handler: get_object_default,
            },
            // cite: frameworks-base SparseArray.java#remove, delete
            MethodSpec {
                name: "remove",
                proto: "(I)V",
                handler: remove,
            },
            MethodSpec {
                name: "delete",
                proto: "(I)V",
                handler: remove,
            },
            // cite: frameworks-base SparseArray.java#removeAt
            MethodSpec {
                name: "removeAt",
                proto: "(I)V",
                handler: remove_at,
            },
            // cite: frameworks-base SparseArray.java#clear
            MethodSpec {
                name: "clear",
                proto: "()V",
                handler: clear,
            },
            // cite: frameworks-base SparseArray.java#valueAt
            MethodSpec {
                name: "valueAt",
                proto: "(I)Ljava/lang/Object;",
                handler: value_at_object,
            },
            // cite: frameworks-base SparseArray.java#keyAt
            MethodSpec {
                name: "keyAt",
                proto: "(I)I",
                handler: key_at,
            },
        ],
    },
    FrameworkClassSpec {
        descriptor: "Landroid/util/SparseLongArray;",
        superclass: Some("Ljava/lang/Object;"),
        interfaces: &["Ljava/lang/Cloneable;"],
        modifiers: ACC_PUBLIC,
        new_instance: None,
        enum_constants: &[],
        static_fields: &[],
        instance_fields: &[],
        methods: &[
            // cite: frameworks-base SparseLongArray.java#SparseLongArray
            MethodSpec {
                name: "<init>",
                proto: "()V",
                handler: init,
            },
            MethodSpec {
                name: "<init>",
                proto: "(I)V",
                handler: init,
            },
            // cite: frameworks-base SparseLongArray.java#size
            MethodSpec {
                name: "size",
                proto: "()I",
                handler: size,
            },
            // cite: frameworks-base SparseLongArray.java#put, append
            MethodSpec {
                name: "put",
                proto: "(IJ)V",
                handler: put_long,
            },
            MethodSpec {
                name: "append",
                proto: "(IJ)V",
                handler: put_long,
            },
            // cite: frameworks-base SparseLongArray.java#get
            MethodSpec {
                name: "get",
                proto: "(I)J",
                handler: get_long,
            },
            MethodSpec {
                name: "get",
                proto: "(IJ)J",
                handler: get_long,
            },
            // cite: frameworks-base SparseLongArray.java#delete
            MethodSpec {
                name: "remove",
                proto: "(I)V",
                handler: remove,
            },
            MethodSpec {
                name: "delete",
                proto: "(I)V",
                handler: remove,
            },
            // cite: frameworks-base SparseLongArray.java#removeAt
            MethodSpec {
                name: "removeAt",
                proto: "(I)V",
                handler: remove_at,
            },
            // cite: frameworks-base SparseLongArray.java#clear
            MethodSpec {
                name: "clear",
                proto: "()V",
                handler: clear,
            },
            // cite: frameworks-base SparseLongArray.java#valueAt
            MethodSpec {
                name: "valueAt",
                proto: "(I)J",
                handler: value_at_long,
            },
            // cite: frameworks-base SparseLongArray.java#keyAt
            MethodSpec {
                name: "keyAt",
                proto: "(I)I",
                handler: key_at,
            },
            // cite: frameworks-base SparseLongArray.java#indexOfKey
            MethodSpec {
                name: "indexOfKey",
                proto: "(I)I",
                handler: index_of_key,
            },
        ],
    },
    FrameworkClassSpec {
        descriptor: "Landroid/util/SparseBooleanArray;",
        superclass: Some("Ljava/lang/Object;"),
        interfaces: &["Ljava/lang/Cloneable;"],
        modifiers: ACC_PUBLIC,
        new_instance: None,
        enum_constants: &[],
        static_fields: &[],
        instance_fields: &[],
        methods: &[
            // cite: frameworks-base SparseBooleanArray.java#SparseBooleanArray
            MethodSpec {
                name: "<init>",
                proto: "()V",
                handler: init,
            },
            MethodSpec {
                name: "<init>",
                proto: "(I)V",
                handler: init,
            },
            // cite: frameworks-base SparseBooleanArray.java#size
            MethodSpec {
                name: "size",
                proto: "()I",
                handler: size,
            },
            // cite: frameworks-base SparseBooleanArray.java#put, append
            MethodSpec {
                name: "put",
                proto: "(IZ)V",
                handler: put_boolean,
            },
            MethodSpec {
                name: "append",
                proto: "(IZ)V",
                handler: put_boolean,
            },
            // cite: frameworks-base SparseBooleanArray.java#get
            MethodSpec {
                name: "get",
                proto: "(I)Z",
                handler: get_boolean,
            },
            MethodSpec {
                name: "get",
                proto: "(IZ)Z",
                handler: get_boolean,
            },
            // cite: frameworks-base SparseBooleanArray.java#delete
            MethodSpec {
                name: "remove",
                proto: "(I)V",
                handler: remove,
            },
            MethodSpec {
                name: "delete",
                proto: "(I)V",
                handler: remove,
            },
            // cite: frameworks-base SparseBooleanArray.java#removeAt
            MethodSpec {
                name: "removeAt",
                proto: "(I)V",
                handler: remove_at,
            },
            // cite: frameworks-base SparseBooleanArray.java#clear
            MethodSpec {
                name: "clear",
                proto: "()V",
                handler: clear,
            },
            // cite: frameworks-base SparseBooleanArray.java#valueAt
            MethodSpec {
                name: "valueAt",
                proto: "(I)Z",
                handler: value_at_boolean,
            },
            // cite: frameworks-base SparseBooleanArray.java#keyAt
            MethodSpec {
                name: "keyAt",
                proto: "(I)I",
                handler: key_at,
            },
        ],
    },
    FrameworkClassSpec {
        descriptor: "Landroid/util/SparseIntArray;",
        superclass: Some("Ljava/lang/Object;"),
        interfaces: &["Ljava/lang/Cloneable;"],
        modifiers: ACC_PUBLIC,
        new_instance: None,
        enum_constants: &[],
        static_fields: &[],
        instance_fields: &[],
        methods: &[
            // cite: frameworks-base SparseIntArray.java#SparseIntArray
            MethodSpec {
                name: "<init>",
                proto: "()V",
                handler: init,
            },
            MethodSpec {
                name: "<init>",
                proto: "(I)V",
                handler: init,
            },
            // cite: frameworks-base SparseIntArray.java#size
            MethodSpec {
                name: "size",
                proto: "()I",
                handler: size,
            },
            // cite: frameworks-base SparseIntArray.java#put, append
            MethodSpec {
                name: "put",
                proto: "(II)V",
                handler: put_int,
            },
            MethodSpec {
                name: "append",
                proto: "(II)V",
                handler: put_int,
            },
            // cite: frameworks-base SparseIntArray.java#get
            MethodSpec {
                name: "get",
                proto: "(I)I",
                handler: get_int,
            },
            MethodSpec {
                name: "get",
                proto: "(II)I",
                handler: get_int_default,
            },
            // cite: frameworks-base SparseIntArray.java#delete
            MethodSpec {
                name: "delete",
                proto: "(I)V",
                handler: remove,
            },
            MethodSpec {
                name: "removeAt",
                proto: "(I)V",
                handler: remove_at,
            },
            // cite: frameworks-base SparseIntArray.java#clear
            MethodSpec {
                name: "clear",
                proto: "()V",
                handler: clear,
            },
            // cite: frameworks-base SparseIntArray.java#keyAt, valueAt, indexOfKey, indexOfValue
            MethodSpec {
                name: "keyAt",
                proto: "(I)I",
                handler: key_at,
            },
            MethodSpec {
                name: "valueAt",
                proto: "(I)I",
                handler: value_at_int,
            },
            MethodSpec {
                name: "indexOfKey",
                proto: "(I)I",
                handler: index_of_key,
            },
            MethodSpec {
                name: "indexOfValue",
                proto: "(I)I",
                handler: index_of_int_value,
            },
        ],
    },
];

fn init(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .initialize_sparse_array(invocation)
        .map(|()| DexExecutionResult::Void))
}

fn size(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .sparse_array_size(invocation)
        .map(DexExecutionResult::Int))
}

fn put_object(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .sparse_array_put(invocation)
        .map(|()| DexExecutionResult::Void))
}

fn get_object(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .sparse_array_get(invocation, None)
        .map(DexExecutionResult::Value))
}

fn get_object_default(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    let default_value = invocation.arguments.get(2).cloned();
    Ok(call
        .vm()
        .sparse_array_get(invocation, default_value)
        .map(DexExecutionResult::Value))
}

fn remove(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .sparse_array_remove(invocation)
        .map(|()| DexExecutionResult::Void))
}

fn remove_at(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .sparse_array_remove_at(invocation)
        .map(|()| DexExecutionResult::Void))
}

fn clear(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .sparse_array_clear(invocation)
        .map(|()| DexExecutionResult::Void))
}

fn value_at_object(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .sparse_array_value_at(invocation)
        .map(DexExecutionResult::Value))
}

fn key_at(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .sparse_array_key_at(invocation)
        .map(DexExecutionResult::Int))
}

fn index_of_key(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .sparse_array_index_of_key(invocation)
        .map(DexExecutionResult::Int))
}

fn put_long(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .sparse_long_array_put(invocation)
        .map(|()| DexExecutionResult::Void))
}

fn get_long(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .sparse_long_array_get(invocation, 0)
        .map(|value| DexExecutionResult::Value(DexValue::Long(value))))
}

fn value_at_long(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .sparse_long_array_value_at(invocation)
        .map(|value| DexExecutionResult::Value(DexValue::Long(value))))
}

fn put_boolean(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .sparse_boolean_array_put(invocation)
        .map(|()| DexExecutionResult::Void))
}

fn get_boolean(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .sparse_boolean_array_get(invocation, 0)
        .map(DexExecutionResult::Int))
}

fn value_at_boolean(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .sparse_boolean_array_value_at(invocation)
        .map(DexExecutionResult::Int))
}

// cite: frameworks-base SparseIntArray.java#put, append
fn put_int(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some([receiver, DexValue::Int(key), DexValue::Int(value)]) = call.args() else {
        return Ok(None);
    };
    if !call.value_is_object_like(receiver) {
        return Ok(None);
    }
    let id = call.value_identity_key(receiver);
    let mut collections = call.collections_mut();
    let entries = collections.sparse_array_entries.entry(id).or_default();
    match entries.binary_search_by_key(key, |(k, _)| *k) {
        Ok(idx) => entries[idx].1 = DexValue::Int(*value),
        Err(idx) => entries.insert(idx, (*key, DexValue::Int(*value))),
    }
    Ok(Some(DexExecutionResult::Void))
}

// cite: frameworks-base SparseIntArray.java#get
fn get_int(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some([receiver, DexValue::Int(key)]) = call.args() else {
        return Ok(None);
    };
    if !call.value_is_object_like(receiver) {
        return Ok(None);
    }
    let id = call.value_identity_key(receiver);
    let value = call
        .collections()
        .sparse_array_entries
        .get(&id)
        .and_then(|entries| {
            entries
                .binary_search_by_key(key, |(k, _)| *k)
                .ok()
                .and_then(|idx| match entries[idx].1 {
                    DexValue::Int(v) => Some(v),
                    _ => None,
                })
        })
        .unwrap_or(0);
    Ok(Some(DexExecutionResult::Int(value)))
}

// cite: frameworks-base SparseIntArray.java#get
fn get_int_default(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some([receiver, DexValue::Int(key), DexValue::Int(default_value)]) = call.args() else {
        return Ok(None);
    };
    if !call.value_is_object_like(receiver) {
        return Ok(None);
    }
    let id = call.value_identity_key(receiver);
    let value = call
        .collections()
        .sparse_array_entries
        .get(&id)
        .and_then(|entries| {
            entries
                .binary_search_by_key(key, |(k, _)| *k)
                .ok()
                .and_then(|idx| match entries[idx].1 {
                    DexValue::Int(v) => Some(v),
                    _ => None,
                })
        })
        .unwrap_or(*default_value);
    Ok(Some(DexExecutionResult::Int(value)))
}

// cite: frameworks-base SparseIntArray.java#valueAt
fn value_at_int(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some([receiver, DexValue::Int(index)]) = call.args() else {
        return Ok(None);
    };
    if !call.value_is_object_like(receiver) {
        return Ok(None);
    }
    let Ok(idx) = usize::try_from(*index) else {
        return Ok(None);
    };
    let id = call.value_identity_key(receiver);
    let value = call
        .collections()
        .sparse_array_entries
        .get(&id)
        .and_then(|entries| entries.get(idx))
        .and_then(|(_, v)| match v {
            DexValue::Int(v) => Some(*v),
            _ => None,
        });
    Ok(value.map(DexExecutionResult::Int))
}

// cite: frameworks-base SparseIntArray.java#indexOfValue
fn index_of_int_value(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some([receiver, DexValue::Int(target)]) = call.args() else {
        return Ok(None);
    };
    if !call.value_is_object_like(receiver) {
        return Ok(None);
    }
    let id = call.value_identity_key(receiver);
    let found = call
        .collections()
        .sparse_array_entries
        .get(&id)
        .and_then(|entries| {
            entries
                .iter()
                .position(|(_, v)| matches!(v, DexValue::Int(n) if n == target))
        })
        .map(|idx| idx as i32)
        .unwrap_or(-1);
    Ok(Some(DexExecutionResult::Int(found)))
}

fn read_long_key(args: &[DexValue], index: usize) -> Option<i64> {
    let DexValue::Long(low) = args.get(index)? else {
        return None;
    };
    let DexValue::Long(high) = args.get(index + 1)? else {
        return None;
    };
    if low != high {
        return None;
    }
    Some(*low)
}

// cite: frameworks-base LongSparseArray.java#LongSparseArray
fn long_sparse_init(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(receiver) = call.arg(0).cloned() else {
        return Ok(None);
    };
    if !call.value_is_object_like(&receiver) {
        return Ok(None);
    }
    let key = call.value_identity_key(&receiver);
    call.collections_mut()
        .long_sparse_array_entries
        .entry(key)
        .or_default();
    Ok(Some(DexExecutionResult::Void))
}

// cite: frameworks-base LongSparseArray.java#size
fn long_sparse_size(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(receiver) = call.arg(0).cloned() else {
        return Ok(None);
    };
    let key = call.value_identity_key(&receiver);
    let len = call
        .collections_mut()
        .long_sparse_array_entries
        .get(&key)
        .map_or(0, Vec::len) as i32;
    Ok(Some(DexExecutionResult::Int(len)))
}

// cite: frameworks-base LongSparseArray.java#clear
fn long_sparse_clear(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(receiver) = call.arg(0).cloned() else {
        return Ok(None);
    };
    let key = call.value_identity_key(&receiver);
    if let Some(entries) = call.collections_mut().long_sparse_array_entries.get_mut(&key) {
        entries.clear();
    }
    Ok(Some(DexExecutionResult::Void))
}

// cite: frameworks-base LongSparseArray.java#put, append
fn long_sparse_put(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(args) = call.args() else {
        return Ok(None);
    };
    if args.len() != 4 || !call.value_is_object_like(&args[0]) {
        return Ok(None);
    }
    let Some(k) = read_long_key(args, 1) else {
        return Ok(None);
    };
    let receiver = args[0].clone();
    let value = args[3].clone();
    let map_key = call.value_identity_key(&receiver);
    let mut collections = call.collections_mut();
    let entries = collections
        .long_sparse_array_entries
        .entry(map_key)
        .or_default();
    match entries.binary_search_by_key(&k, |(existing, _)| *existing) {
        Ok(idx) => entries[idx].1 = value,
        Err(idx) => entries.insert(idx, (k, value)),
    }
    Ok(Some(DexExecutionResult::Void))
}

// cite: frameworks-base LongSparseArray.java#get
fn long_sparse_get(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(args) = call.args() else {
        return Ok(None);
    };
    if args.len() != 3 || !call.value_is_object_like(&args[0]) {
        return Ok(None);
    }
    let Some(k) = read_long_key(args, 1) else {
        return Ok(None);
    };
    let map_key = call.value_identity_key(&args[0]);
    let value = call
        .collections_mut()
        .long_sparse_array_entries
        .get(&map_key)
        .and_then(|entries| {
            entries
                .binary_search_by_key(&k, |(existing, _)| *existing)
                .ok()
                .map(|idx| entries[idx].1.clone())
        })
        .unwrap_or(DexValue::Null);
    Ok(Some(DexExecutionResult::Value(value)))
}

// cite: frameworks-base LongSparseArray.java#get
fn long_sparse_get_default(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(args) = call.args() else {
        return Ok(None);
    };
    if args.len() != 4 || !call.value_is_object_like(&args[0]) {
        return Ok(None);
    }
    let Some(k) = read_long_key(args, 1) else {
        return Ok(None);
    };
    let default_value = args[3].clone();
    let map_key = call.value_identity_key(&args[0]);
    let value = call
        .collections_mut()
        .long_sparse_array_entries
        .get(&map_key)
        .and_then(|entries| {
            entries
                .binary_search_by_key(&k, |(existing, _)| *existing)
                .ok()
                .map(|idx| entries[idx].1.clone())
        })
        .unwrap_or(default_value);
    Ok(Some(DexExecutionResult::Value(value)))
}

// cite: frameworks-base LongSparseArray.java#remove, delete
fn long_sparse_remove(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(args) = call.args() else {
        return Ok(None);
    };
    if args.len() != 3 || !call.value_is_object_like(&args[0]) {
        return Ok(None);
    }
    let Some(k) = read_long_key(args, 1) else {
        return Ok(None);
    };
    let map_key = call.value_identity_key(&args[0]);
    if let Some(entries) = call.collections_mut().long_sparse_array_entries.get_mut(&map_key) {
        if let Ok(idx) = entries.binary_search_by_key(&k, |(existing, _)| *existing) {
            entries.remove(idx);
        }
    }
    Ok(Some(DexExecutionResult::Void))
}

// cite: frameworks-base LongSparseArray.java#keyAt
fn long_sparse_key_at(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some([receiver, DexValue::Int(index)]) = call.args() else {
        return Ok(None);
    };
    let Ok(idx) = usize::try_from(*index) else {
        return Ok(None);
    };
    let map_key = call.value_identity_key(receiver);
    let Some(key) = call
        .collections_mut()
        .long_sparse_array_entries
        .get(&map_key)
        .and_then(|entries| entries.get(idx))
        .map(|(k, _)| *k)
    else {
        return Ok(None);
    };
    Ok(Some(DexExecutionResult::Value(DexValue::Long(key))))
}

// cite: frameworks-base LongSparseArray.java#valueAt
fn long_sparse_value_at(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some([receiver, DexValue::Int(index)]) = call.args() else {
        return Ok(None);
    };
    let Ok(idx) = usize::try_from(*index) else {
        return Ok(None);
    };
    let map_key = call.value_identity_key(receiver);
    let Some(value) = call
        .collections_mut()
        .long_sparse_array_entries
        .get(&map_key)
        .and_then(|entries| entries.get(idx))
        .map(|(_, v)| v.clone())
    else {
        return Ok(None);
    };
    Ok(Some(DexExecutionResult::Value(value)))
}

// cite: frameworks-base LongSparseArray.java#removeAt
fn long_sparse_remove_at(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some([receiver, DexValue::Int(index)]) = call.args() else {
        return Ok(None);
    };
    let Ok(idx) = usize::try_from(*index) else {
        return Ok(None);
    };
    let map_key = call.value_identity_key(receiver);
    if let Some(entries) = call.collections_mut().long_sparse_array_entries.get_mut(&map_key) {
        if idx < entries.len() {
            entries.remove(idx);
        }
    }
    Ok(Some(DexExecutionResult::Void))
}

// cite: frameworks-base LongSparseArray.java#indexOfKey
fn long_sparse_index_of_key(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(args) = call.args() else {
        return Ok(None);
    };
    if args.len() != 3 || !call.value_is_object_like(&args[0]) {
        return Ok(None);
    }
    let Some(k) = read_long_key(args, 1) else {
        return Ok(None);
    };
    let map_key = call.value_identity_key(&args[0]);
    let index = call
        .collections_mut()
        .long_sparse_array_entries
        .get(&map_key)
        .map_or(-1, |entries| {
            match entries.binary_search_by_key(&k, |(existing, _)| *existing) {
                Ok(idx) => idx as i32,
                Err(idx) => !(idx as i32),
            }
        });
    Ok(Some(DexExecutionResult::Int(index)))
}

fn lru_cache_init(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(receiver) = call.arg(0) else {
        return Ok(None);
    };
    let key = call.value_identity_key(receiver);
    call.collections_mut().map_entries.entry(key).or_default();
    Ok(Some(DexExecutionResult::Void))
}

fn lru_cache_get(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some([receiver, k]) = call.args() else {
        return Ok(None);
    };
    let map_key = call.value_identity_key(receiver);
    let entry_key = call.value_identity_key(k);
    let val = call
        .collections()
        .map_entries
        .get(&map_key)
        .and_then(|m| m.get(&entry_key))
        .map(|(_, v)| v.clone())
        .unwrap_or(DexValue::Null);
    Ok(Some(DexExecutionResult::Value(val)))
}

fn lru_cache_put(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some([receiver, k, v]) = call.args() else {
        return Ok(None);
    };
    let map_key = call.value_identity_key(receiver);
    let entry_key = call.value_identity_key(k);
    let prev = call
        .collections_mut()
        .map_entries
        .entry(map_key)
        .or_default()
        .insert(entry_key, (k.clone(), v.clone()))
        .map(|(_, old)| old)
        .unwrap_or(DexValue::Null);
    Ok(Some(DexExecutionResult::Value(prev)))
}

fn lru_cache_remove(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some([receiver, k]) = call.args() else {
        return Ok(None);
    };
    let map_key = call.value_identity_key(receiver);
    let entry_key = call.value_identity_key(k);
    let prev = call
        .collections_mut()
        .map_entries
        .get_mut(&map_key)
        .and_then(|m| m.remove(&entry_key))
        .map(|(_, old)| old)
        .unwrap_or(DexValue::Null);
    Ok(Some(DexExecutionResult::Value(prev)))
}

fn lru_cache_size(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(receiver) = call.arg(0) else {
        return Ok(None);
    };
    let map_key = call.value_identity_key(receiver);
    let len = call
        .collections()
        .map_entries
        .get(&map_key)
        .map_or(0, |m| m.len()) as i32;
    Ok(Some(DexExecutionResult::Int(len)))
}

fn lru_cache_evict_all(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(receiver) = call.arg(0) else {
        return Ok(None);
    };
    let map_key = call.value_identity_key(receiver);
    if let Some(m) = call.collections_mut().map_entries.get_mut(&map_key) {
        m.clear();
    }
    Ok(Some(DexExecutionResult::Void))
}
