trait Event<Value> {
    fn fold(&self, acc: Value)->Value;
}

pub struct EventSourcePuller<'a, Value> {
    starting: Box<dyn Fn() -> Value + 'a>,
    cache: Option<Value>,
}

impl<'a, Value> EventSourcePuller<'a, Value> {
    pub fn new<F>(starting: F) -> Self
        where
            F: Fn() -> Value + 'a,
    {
        Self {
            starting: Box::new(starting),
            cache: None,
        }
    }

    fn calculate<E: Event<Value>>(&self, events: &[E]) -> Value {
        events.iter().fold(
            (self.starting)(),
            |value, event| event.fold(value),
        )
    }

    pub fn get<E: Event<Value>>(&mut self, events: &[E]) -> &Value {
        if self.cache.is_none() {
            self.cache = Some(self.calculate(events));
        }

        self.cache.as_ref().unwrap()
    }

    fn invalidate_cache(&mut self) {
        self.cache = None;
    }
}

/// Convenience constructor for values that implement Clone.
impl<'a, Value: Clone + 'a> EventSourcePuller<'a, Value> {
    pub fn from_value(value: Value) -> Self {
        Self::new(move || value.clone())
    }
}

