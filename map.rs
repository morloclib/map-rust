// Map a b is a BTreeMap: keys are ordered, as in the C++ std::map, so keys,
// values, toList and folds visit keys in ascending order. Where pairs repeat a
// key, the last pair wins.

use std::collections::BTreeMap;

pub fn morloc_map_pack<K: Ord + Clone, V: Clone>(xs: &[(K, V)]) -> BTreeMap<K, V> {
    xs.iter().cloned().collect()
}

pub fn morloc_map_unpack<K: Clone, V: Clone>(m: &BTreeMap<K, V>) -> Vec<(K, V)> {
    m.iter().map(|(k, v)| (k.clone(), v.clone())).collect()
}

pub fn morloc_map_empty<K: Ord, V>() -> BTreeMap<K, V> {
    BTreeMap::new()
}

pub fn morloc_map_singleton<K: Ord + Clone, V: Clone>(k: &K, v: &V) -> BTreeMap<K, V> {
    let mut m = BTreeMap::new();
    m.insert(k.clone(), v.clone());
    m
}

pub fn morloc_map_from_list<K: Ord, V>(xs: Vec<(K, V)>) -> BTreeMap<K, V> {
    xs.into_iter().collect()
}

pub fn morloc_map_to_list<K, V>(m: BTreeMap<K, V>) -> Vec<(K, V)> {
    m.into_iter().collect()
}

pub fn morloc_map_lookup<K: Ord, V: Clone>(k: &K, m: &BTreeMap<K, V>) -> Option<V> {
    m.get(k).cloned()
}

pub fn morloc_map_member<K: Ord, V>(k: &K, m: &BTreeMap<K, V>) -> bool {
    m.contains_key(k)
}

pub fn morloc_map_size<K, V>(m: &BTreeMap<K, V>) -> u64 {
    m.len() as u64
}

pub fn morloc_map_insert<K: Ord + Clone, V: Clone>(k: &K, v: &V, mut m: BTreeMap<K, V>) -> BTreeMap<K, V> {
    m.insert(k.clone(), v.clone());
    m
}

pub fn morloc_map_delete<K: Ord, V>(k: &K, mut m: BTreeMap<K, V>) -> BTreeMap<K, V> {
    m.remove(k);
    m
}

pub fn morloc_map_keys<K: Clone, V>(m: &BTreeMap<K, V>) -> Vec<K> {
    m.keys().cloned().collect()
}

pub fn morloc_map_values<K, V: Clone>(m: &BTreeMap<K, V>) -> Vec<V> {
    m.values().cloned().collect()
}

// Right-biased: on a shared key the value of `b` wins.
pub fn morloc_map_union<K: Ord + Clone, V: Clone>(mut a: BTreeMap<K, V>, b: &BTreeMap<K, V>) -> BTreeMap<K, V> {
    for (k, v) in b {
        a.insert(k.clone(), v.clone());
    }
    a
}

// On a shared key the result is f(value in a, value in b).
pub fn morloc_map_union_with<K: Ord + Clone, V: Clone, F: Fn(&V, &V) -> V>(
    f: F,
    mut a: BTreeMap<K, V>,
    b: &BTreeMap<K, V>,
) -> BTreeMap<K, V> {
    for (k, v) in b {
        match a.get_mut(k) {
            Some(x) => *x = f(x, v),
            None => {
                a.insert(k.clone(), v.clone());
            }
        }
    }
    a
}

pub fn morloc_map_intersection_with<K: Ord + Clone, V, F: Fn(&V, &V) -> V>(
    f: F,
    a: &BTreeMap<K, V>,
    b: &BTreeMap<K, V>,
) -> BTreeMap<K, V> {
    a.iter()
        .filter_map(|(k, x)| b.get(k).map(|y| (k.clone(), f(x, y))))
        .collect()
}

pub fn morloc_map_difference<K: Ord, V>(mut a: BTreeMap<K, V>, b: &BTreeMap<K, V>) -> BTreeMap<K, V> {
    a.retain(|k, _| !b.contains_key(k));
    a
}

pub fn morloc_map_map_values<K: Ord + Clone, V, W, F: Fn(&V) -> W>(f: F, m: &BTreeMap<K, V>) -> BTreeMap<K, W> {
    m.iter().map(|(k, v)| (k.clone(), f(v))).collect()
}

// Keys are visited in ascending order; where f maps two keys to one, the value
// of the greater original key wins.
pub fn morloc_map_map_keys<K, J: Ord, V: Clone, F: Fn(&K) -> J>(f: F, m: &BTreeMap<K, V>) -> BTreeMap<J, V> {
    m.iter().map(|(k, v)| (f(k), v.clone())).collect()
}

pub fn morloc_map_map_with_key<K: Ord + Clone, V, W, F: Fn(&K, &V) -> W>(f: F, m: &BTreeMap<K, V>) -> BTreeMap<K, W> {
    m.iter().map(|(k, v)| (k.clone(), f(k, v))).collect()
}

pub fn morloc_map_filter<K: Ord, V, F: Fn(&K, &V) -> bool>(f: F, mut m: BTreeMap<K, V>) -> BTreeMap<K, V> {
    m.retain(|k, v| f(k, v));
    m
}

pub fn morloc_map_fold_with_key<K, V, C: Clone, F: Fn(&C, &K, &V) -> C>(f: F, init: &C, m: &BTreeMap<K, V>) -> C {
    m.iter().fold(init.clone(), |acc, (k, v)| f(&acc, k, v))
}
