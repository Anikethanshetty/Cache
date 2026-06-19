use std::{collections::{HashMap, VecDeque}, hash::Hash};


struct Cache<K,V> {
    map : HashMap<K,V>,
    order : VecDeque<K>,
    capacity: usize
}

impl<K:Hash + Eq + Clone,V> Cache<K,V> {
    fn new( capacity: usize) -> Self {
        Self { 
            map: HashMap::with_capacity(capacity), 
            order: VecDeque::with_capacity(capacity), 
            capacity 
        }
    }

    fn insert(&mut self,key:K,value:V) {

        if self.capacity == 0 {
            return;
        }
        if self.map.contains_key(&key) {
            self.map.insert(key, value);
            return;
        }
        if self.map.len() >= self.capacity {
            if let Some(oldest) = self.order.pop_front() {
                self.map.remove(&oldest);
            }
        }
        self.order.push_back(key.clone());
        self.map.insert(key, value);

    }

    fn get(&self,key:K) -> Option<&V>{
        self.map.get(&key)
    }

    fn len(&self) -> usize {
        self.map.len()
    }
}


 fn main() {

    let mut cache = Cache::new(3);
    cache.insert("a", 1);
    cache.insert("b", 2);
    cache.insert("c", 3);
    assert_eq!(cache.len(), 3);

    cache.insert("d", 4); 
    assert_eq!(cache.get(&"a"), None);
    assert_eq!(cache.get(&"d"), Some(&4));

    let mut empty_cache = Cache::new(0);
    empty_cache.insert("0", 0);
    assert_eq!(empty_cache.get(&"0"), None);
    assert_eq!(empty_cache.len(), 0);

    println!("Cache works! len = {}", cache.len());
}