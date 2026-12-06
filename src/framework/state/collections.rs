use std::collections::HashMap;

use crate::dex_interpreter::DexValue;

use super::ObjectMap;

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct RuntimeSubList {
    pub(crate) parent_key: String,
    pub(crate) from_index: usize,
    pub(crate) to_index: usize,
}

#[derive(Debug, Clone, Default)]
pub(crate) struct OrderedMap {
    index: crate::fxhash::FxHashMap<String, usize>,
    entries: Vec<(String, (DexValue, DexValue))>,
}

impl OrderedMap {
    pub(crate) fn len(&self) -> usize {
        self.entries.len()
    }

    pub(crate) fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }

    pub(crate) fn clear(&mut self) {
        self.index.clear();
        self.entries.clear();
    }

    pub(crate) fn contains_key(&self, key: &str) -> bool {
        self.index.contains_key(key)
    }

    pub(crate) fn get(&self, key: &str) -> Option<&(DexValue, DexValue)> {
        self.index.get(key).map(|&idx| &self.entries[idx].1)
    }

    pub(crate) fn insert(
        &mut self,
        key: String,
        value: (DexValue, DexValue),
    ) -> Option<(DexValue, DexValue)> {
        if let Some(&idx) = self.index.get(&key) {
            Some(std::mem::replace(&mut self.entries[idx].1, value))
        } else {
            let idx = self.entries.len();
            self.index.insert(key.clone(), idx);
            self.entries.push((key, value));
            None
        }
    }

    pub(crate) fn remove(&mut self, key: &str) -> Option<(DexValue, DexValue)> {
        let idx = self.index.remove(key)?;
        let (_, removed) = self.entries.remove(idx);
        for value in self.index.values_mut() {
            if *value > idx {
                *value -= 1;
            }
        }
        Some(removed)
    }

    pub(crate) fn values(&self) -> impl Iterator<Item = &(DexValue, DexValue)> {
        self.entries.iter().map(|(_, v)| v)
    }

    pub(crate) fn iter(&self) -> impl Iterator<Item = (&String, &(DexValue, DexValue))> {
        self.entries.iter().map(|(k, v)| (k, v))
    }

    pub(crate) fn keys(&self) -> impl Iterator<Item = &String> {
        self.entries.iter().map(|(k, _)| k)
    }
}

pub(crate) struct CollectionState {
    pub(crate) map_entries: ObjectMap<OrderedMap>,
    pub(crate) map_entry_objects: HashMap<String, (DexValue, DexValue)>,
    pub(crate) list_entries: ObjectMap<Vec<DexValue>>,
    pub(crate) list_sub_lists: ObjectMap<RuntimeSubList>,
    pub(crate) tree_set_comparators: HashMap<String, DexValue>,
    pub(crate) iterator_entries: HashMap<String, Vec<DexValue>>,
    pub(crate) iterator_positions: HashMap<String, usize>,
    pub(crate) iterator_sources: HashMap<String, String>,
    pub(crate) iterator_last_returned_indices: HashMap<String, usize>,
    pub(crate) sparse_array_entries: ObjectMap<Vec<(i32, DexValue)>>,
    pub(crate) long_sparse_array_entries: ObjectMap<Vec<(i64, DexValue)>>,
    pub(crate) json_entries: HashMap<(String, String), DexValue>,
    pub(crate) bundle_entries: HashMap<(String, String), DexValue>,
    pub(crate) content_values_entries: HashMap<(String, String), DexValue>,
    pub(crate) random_seeds: HashMap<String, i64>,
    pub(crate) atomic_boolean_values: ObjectMap<i32>,
    pub(crate) atomic_integer_values: ObjectMap<i32>,
    pub(crate) atomic_reference_values: ObjectMap<DexValue>,
    pub(crate) weak_reference_values: ObjectMap<DexValue>,
    pub(crate) condition_waiters: HashMap<String, Vec<DexValue>>,
    pub(crate) content_providers: HashMap<String, DexValue>,
}

impl CollectionState {
    pub(crate) fn new() -> Self {
        Self {
            map_entries: ObjectMap::default(),
            map_entry_objects: HashMap::new(),
            list_entries: ObjectMap::default(),
            list_sub_lists: ObjectMap::default(),
            tree_set_comparators: HashMap::new(),
            iterator_entries: HashMap::new(),
            iterator_positions: HashMap::new(),
            iterator_sources: HashMap::new(),
            iterator_last_returned_indices: HashMap::new(),
            sparse_array_entries: ObjectMap::default(),
            long_sparse_array_entries: ObjectMap::default(),
            json_entries: HashMap::new(),
            bundle_entries: HashMap::new(),
            content_values_entries: HashMap::new(),
            random_seeds: HashMap::new(),
            atomic_boolean_values: ObjectMap::default(),
            atomic_integer_values: ObjectMap::default(),
            atomic_reference_values: ObjectMap::default(),
            weak_reference_values: ObjectMap::default(),
            condition_waiters: HashMap::new(),
            content_providers: HashMap::new(),
        }
    }
}
