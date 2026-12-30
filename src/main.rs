fn main() {
    println!("Hello, world!");

    // let mut ledger = LazyLedger::<Vec<u8>>::from_value(vec![]);
    // ledger.push(|mut val: Vec<u8>|{val.push(0);val});
    // ledger.push(|mut val: Vec<u8>|{val.push(10);val});
    // ledger.push(|mut val: Vec<u8>|{val.push(0);val});
    // let bytes = ledger.get();
    // println!("{:?}", bytes);
    // let bytes = ledger.get();
    // println!("{:?}", bytes);
    // ledger.push(|mut val: Vec<u8>|{val.push(0);val});
    // let bytes = ledger.get();
    // println!("{:?}", bytes);


    let mut ledger =
        EventSourcing::<MyVal>::new(test);
        
    ledger.push(|output: MyVal<'static>|{
        let new_function: MyVal = Box::new(move |x|x + output.stuff(x));
        new_function
    }); 
    ledger.push(testicles); 
    let x = ledger.get();
    println!("0 {}", x.stuff(0));
    println!("1 {}", x.stuff(1));
    println!("2 {}", x.stuff(2));
    println!("3 {}", x.stuff(3));
}
fn testicles(value: MyVal<'static>)->MyVal<'static>{
    value
}

trait MyValTrait{
    fn stuff(&self, x: u8)->u8;
}
impl<F: Fn(u8)->u8> MyValTrait for F{
    fn stuff(&self, x: u8)->u8 {
        (self)(x)
    }
}
type MyVal<'a> = Box<dyn MyValTrait + 'a>;

fn test<'a>()->MyVal<'a>{
    Box::new(ident)
}
fn ident(x: u8)->u8{
    x
}




type LedgerEvent<'a, Value> =
    Box<dyn Fn(Value) -> Value + 'a>;

struct EventSourcing<'a, Value> {
    starting: Box<dyn Fn() -> Value + 'a>,
    events: Vec<LedgerEvent<'a, Value>>,
    cache: Option<Value>,
}

impl<'a, Value> EventSourcing<'a, Value> {
    fn new<F>(starting: F) -> Self
        where
            F: Fn() -> Value + 'a,
    {
        Self {
            starting: Box::new(starting),
            events: Vec::new(),
            cache: None,
        }
    }
    fn push<F>(&mut self, function: F)
        where
            F: Fn(Value) -> Value + 'a,
    {
        self.events.push(Box::new(function));
        self.invalidate_cache()
    }

    fn calculate(&self) -> Value {
        self.events.iter().fold(
            (self.starting)(),
            |value, function| function(value),
        )
    }

    fn get(&mut self) -> &Value {
        if self.cache.is_none() {
            self.cache = Some(self.calculate());
        }

        self.cache.as_ref().unwrap()
    }

    fn invalidate_cache(&mut self) {
        self.cache = None;
    }

    fn len(&self) -> usize {
        self.events.len()
    }
    fn is_empty(&self) -> bool {
        self.events.is_empty()
    }
}

/// Convenience constructor for values that implement Clone.
impl<'a, Value: Clone + 'a> EventSourcing<'a, Value> {
    fn from_value(value: Value) -> Self {
        Self::new(move || value.clone())
    }
}