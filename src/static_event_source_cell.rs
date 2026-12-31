




pub struct StaticEventSourceCell<InputGenerator, Input, List = Start>
    where
        List: Folder<Input>,
    //     InputGenerator: Fn()->Input
{
    list: List,
    input_generator: InputGenerator,
    cache: List::Output
}



impl<Input, InputGenerator: Fn()->Input> StaticEventSourceCell<InputGenerator, Input, Start> {
    pub fn new(input: InputGenerator) -> Self {
        Self { list: Start, cache: input(), input_generator: input }
    }
}

impl<List, Input, InputGenerator> StaticEventSourceCell<InputGenerator, Input, List> 
    where
        List: Folder<Input>,
        InputGenerator: Fn()->Input
{
    pub fn calculate(&self) -> List::Output {
        self.list.fold((self.input_generator)())
    }
    pub fn get(&self) -> &List::Output {
        &self.cache
    }
    pub fn push<T: Folder<List::Output>>(self, elem: T) -> StaticEventSourceCell<InputGenerator, Input, Node<List, T>> {
        StaticEventSourceCell::<InputGenerator, Input, Node<List, T>> {
            cache: elem.fold(self.cache),
            list: Node::<List, T>{
                prev: self.list,
                elem
            },
            input_generator: self.input_generator,
        }
    }
}
impl<A, B, List, Input, InputGenerator> StaticEventSourceCell<InputGenerator, Input, Node<Node<List, A>, B>> 
    where
        List: Folder<Input>,

        Node<Node<List, A>, B>: Folder<Input>,
        Node<List, B>: Folder<Input>,
        
        InputGenerator: Fn()->Input
{

    pub fn remove_one(self) -> StaticEventSourceCell<InputGenerator, Input, Node<List, B>> {
        let list = self.list.remove_one();
        let cache = list.fold((self.input_generator)());
        StaticEventSourceCell { list, input_generator: self.input_generator, cache }
    }
}


pub struct Start;

pub struct Node<PrevNode, T>{
    prev: PrevNode,
    elem: T
}
impl<PrevNode, T> Node<PrevNode, T> {
    fn last(&self) -> &T {
        &self.elem
    }
    pub fn pop_tuple(self) -> (PrevNode, T) {
        (self.prev, self.elem)
    }
    pub fn pop(self) -> PrevNode {
        self.prev
    }
}
impl<PrevNode, A, B> Node<Node<PrevNode, A>, B> {
    pub fn remove_one(self) -> Node<PrevNode, B> {
        Node {
            prev: self.prev.pop(),
            elem: self.elem
        }
    }
}
impl<PrevNode, A, B, C> Node<Node<Node<PrevNode, A>, B>, C> {
    pub fn remove_two(self) -> Node<Node<PrevNode, B>, C> {
        Node {
            prev: self.prev.remove_one(),
            elem: self.elem
        }
    }
}



pub trait Folder<Input>{
    type Output;
    
    fn fold(&self, accumulator: Input) -> Self::Output;
}
impl<Input> Folder<Input> for Start{
    type Output = Input;
    fn fold(&self, accumulator: Input) -> Self::Output {
        accumulator
    }
}


impl<PrevNode, T, TInput, PrevInput> Folder<PrevInput> for Node<PrevNode, T>
    where
        PrevNode: Folder<PrevInput, Output = TInput>,
        T: Folder<TInput>,
{
    type Output = T::Output;

    fn fold(&self, accumulator: PrevInput) -> Self::Output {
        self.elem.fold(self.prev.fold(accumulator))
    }
}

impl<Input, Output, F> Folder<Input> for F 
    where F: Fn(Input) -> Output
{
    type Output = Output;
    
    fn fold(&self, accumulator: Input) -> Self::Output {
        self(accumulator)
    }
}