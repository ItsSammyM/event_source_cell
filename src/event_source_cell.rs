type Event<'a, Value> =
    Box<dyn Fn(Value) -> Value + 'a>;

pub struct EventSourceCell<'a, Value> {
    starting: Box<dyn Fn() -> Value + 'a>,
    events: Vec<Event<'a, Value>>,
    cache: Option<Value>,
}

impl<'a, Value> EventSourceCell<'a, Value> {
    pub fn new<F>(starting: F) -> Self
        where
            F: Fn() -> Value + 'a,
    {
        Self {
            starting: Box::new(starting),
            events: Vec::new(),
            cache: None,
        }
    }
    pub fn push<F>(&mut self, function: F) -> &mut Self
        where
            F: Fn(Value) -> Value + 'a,
    {
        self.events.push(Box::new(function));
        self.invalidate_cache();
        self
    }

    fn calculate(&self) -> Value {
        self.events.iter().fold(
            (self.starting)(),
            |value, function| function(value),
        )
    }

    pub fn get(&mut self) -> &Value {
        if self.cache.is_none() {
            self.cache = Some(self.calculate());
        }

        self.cache.as_ref().unwrap()
    }

    fn invalidate_cache(&mut self) {
        self.cache = None;
    }

    pub fn len(&self) -> usize {
        self.events.len()
    }
    pub fn is_empty(&self) -> bool {
        self.events.is_empty()
    }
}

/// Convenience constructor for values that implement Clone.
impl<'a, Value: Clone + 'a> EventSourceCell<'a, Value> {
    pub fn from_value(value: Value) -> Self {
        Self::new(move || value.clone())
    }
}