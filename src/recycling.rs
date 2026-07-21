
pub trait Recycle<T> {
    
    fn new_element(&self) -> T;

    fn recycle(&self, element: &mut T);
}

#[derive(Clone, Debug, Default)]
pub struct DefaultRecycle(());

#[derive(Clone, Debug)]
pub struct WithCapacity {
    min: usize,
    max: usize,
}

#[inline(always)]
pub(crate) fn take<R, T>(element: &mut T, recycle: &R) -> T
where
    R: Recycle<T>,
{ panic!("STUB: not implemented") }

impl DefaultRecycle {
    
    pub const fn new() -> Self {
        Self(())
    }
}

impl<T> Recycle<T> for DefaultRecycle
where
    T: Default + Clone,
{
    fn new_element(&self) -> T { panic!("STUB: not implemented") }

    fn recycle(&self, element: &mut T) { panic!("STUB: not implemented") }
}

impl WithCapacity {
    
    pub const fn new() -> Self {
        Self {
            max: core::usize::MAX,
            min: 0,
        }
    }

    pub const fn with_max_capacity(self, max: usize) -> Self {
        Self { max, ..self }
    }

    pub const fn with_min_capacity(self, min: usize) -> Self {
        Self { min, ..self }
    }

    pub fn min_capacity(&self) -> usize { panic!("STUB: not implemented") }

    pub fn max_capacity(&self) -> usize { panic!("STUB: not implemented") }
}

impl Default for WithCapacity {
    fn default() -> Self { panic!("STUB: not implemented") }
}

feature! {
    #![feature = "alloc"]
    use alloc::{
        collections::{VecDeque, BinaryHeap},
        string::String,
        sync::Arc,
        vec::Vec,
    };

    impl<T, R> Recycle<T> for Arc<R>
    where
        R: Recycle<T>,
    {
        #[inline]
        fn new_element(&self) -> T { panic!("STUB: not implemented") }

        #[inline]
        fn recycle(&self, element: &mut T) { panic!("STUB: not implemented") }
    }

    impl<T> Recycle<Vec<T>> for WithCapacity {
        fn new_element(&self) -> Vec<T> { panic!("STUB: not implemented") }

        fn recycle(&self, element: &mut Vec<T>) { panic!("STUB: not implemented") }
    }

    impl Recycle<String> for WithCapacity {
        fn new_element(&self) -> String { panic!("STUB: not implemented") }

        fn recycle(&self, element: &mut String) { panic!("STUB: not implemented") }
    }

    impl<T> Recycle<VecDeque<T>> for WithCapacity {
        fn new_element(&self) -> VecDeque<T> { panic!("STUB: not implemented") }

        fn recycle(&self, element: &mut VecDeque<T>) { panic!("STUB: not implemented") }
    }

    impl<T: core::cmp::Ord> Recycle<BinaryHeap<T>> for WithCapacity {
        fn new_element(&self) -> BinaryHeap<T> { panic!("STUB: not implemented") }

        fn recycle(&self, element: &mut BinaryHeap<T>) { panic!("STUB: not implemented") }
    }
}

feature! {
    #![feature = "std"]
    use std::{hash::{Hash, BuildHasher}, collections::{HashMap, HashSet}};

    impl<K, V, S> Recycle<HashMap<K, V, S>> for WithCapacity
    where
        K: Hash + Eq,
        S: BuildHasher + Default
    {
        fn new_element(&self) -> HashMap<K, V, S> { panic!("STUB: not implemented") }

        fn recycle(&self, element: &mut HashMap<K, V, S>) { panic!("STUB: not implemented") }
    }

    impl<K, S> Recycle<HashSet<K, S>> for WithCapacity
    where
        K: Hash + Eq,
        S: BuildHasher + Default
    {
        fn new_element(&self) -> HashSet<K, S> { panic!("STUB: not implemented") }

        fn recycle(&self, element: &mut HashSet<K, S>) { panic!("STUB: not implemented") }
    }
}
