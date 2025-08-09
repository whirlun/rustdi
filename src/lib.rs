use std::any::{Any, TypeId};
use std::collections::HashMap;

pub use di_macro::*;

pub trait Bean {
}

#[derive(Debug)]
pub struct Context {
    pub registry: HashMap<TypeId, Option<Box<dyn Any>>>,
}

impl Context {
    pub fn new() -> Self {
        Self {
            registry: HashMap::new(),
        }
    }

    pub fn get<T: Bean + Clone + 'static>(&mut self) -> Option<T> {
        let typeid = TypeId::of::<T>();
        if let Some(Some(bean)) = self.registry.get(&typeid) {
            if let Some(bean) = bean.downcast_ref::<T>() {
                return Some(bean.clone());
            } 
        }
        None
    }
}

impl Default for Context {
    fn default() -> Self {
        Self::new()
    }
}

#[macro_export]
macro_rules! context {
    () => {};
    (@begin $($tts: tt)*) => {
        loop {use rust_di::Context;
        use std::any::{Any, TypeId};
        let mut cont = Context::new();
        context!(@process(cont) $($tts)*);}
    };
    (@process($param: ident) $ident: ident ($(args: ident = $values: expr)*)) => {
        let val:Box<dyn Any> = Box::new($ident::new(&mut $param, $($values)*));
        $param.registry.insert(TypeId::of::<$ident>(), Some(val));
        context!(@end($param));
    };
    (@process($param: ident) $ident: ident($($args: ident =$values: expr)*), $($tts: tt)*) => {
        let val:Box<dyn Any> = Box::new($ident::new(&mut $param, $($values)*));
        $param.registry.insert(TypeId::of::<$ident>(), Some(val));
        context!(@process($param) $($tts)*);
    };
    (@end($param: ident)) => {
        let mut visited: Vec<Box<dyn Any>> = vec![];
        let all_types = $param.registry.keys().clone().collect::<Vec<&TypeId>>();
        for t in all_types.iter() {
            
        }
        break $param;
    };
    ($($tts: tt)*) => {
        context!(@begin $($tts)*);
    }
}
