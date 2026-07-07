use std::sync::Mutex;
use once_cell::sync::Lazy;

pub struct VectorPool<T> {
    pool: Mutex<Vec<Vec<T>>>,
}

impl<T> VectorPool<T> {
    pub fn new() -> Self {
        Self {
            pool: Mutex::new(Vec::new()),
        }
    }

    pub fn acquire(&self) -> Vec<T> {
        if let Ok(mut pool) = self.pool.lock() {
            pool.pop().unwrap_or_else(Vec::new)
        } else {
            Vec::new()
        }
    }

    pub fn release(&self, mut vec: Vec<T>) {
        vec.clear();
        if let Ok(mut pool) = self.pool.lock() {
            pool.push(vec);
        }
    }
}

pub static F64_VEC_POOL: Lazy<VectorPool<f64>> = Lazy::new(VectorPool::new);
