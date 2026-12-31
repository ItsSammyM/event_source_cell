mod event_source_cell;
mod event_source_puller;
mod static_event_source_cell;

use event_source_cell::*;

use crate::{event_source_puller::EventSourcePuller, static_event_source_cell::StaticEventSourceCell};

fn main() {
    println!("Hello, world!");

    let x = StaticEventSourceCell::new(||10u8)
        .push(|x|x + 1)
        .push(|x|x > 10)
        // .remove_one()
        .push(|x|if x {"hi".to_string()} else {"bye".to_string()});
        

    

    
    // x.remove::<1>();

    println!("{}", x.get());

    // let mut ledger = EventSourceCell::<Vec<u8>>::from_value(vec![]);

    // ledger
    //     .push(|mut val: Vec<u8>|{val.push(0);val})
    //     .push(|mut val: Vec<u8>|{val.push(10);val})
    //     .push(|mut val: Vec<u8>|{val.push(0);val});

    // let bytes = ledger.get();
    // println!("{:?}", bytes);
    // let bytes = ledger.get();
    // println!("{:?}", bytes);
    // ledger.push(|mut val: Vec<u8>|{val.remove(1);val});
    // let bytes = ledger.get();
    // println!("{:?}", bytes);




















    
    // type PlayerIndex = usize;
    // struct Player{framed: bool, doused: bool}
    // struct Game<'a>{
    //     players: &'a [Player]
    // }

    // let game = Game{players: &[
    //     Player{framed: false, doused: false},
    //     Player{framed: true, doused: true},
    //     Player{framed: false, doused: true}
    // ]};




    // let mut sus_aura_fn = EventSourceCell::<Box<dyn Fn(&Game, PlayerIndex)->bool>>::new(||Box::new(|_: &Game, _: PlayerIndex|false));

    // sus_aura_fn

    //     //framer
    //     .push(|sus_aura_fn|{

    //         Box::new(move |game: &Game, player: PlayerIndex|game.players[player].framed || sus_aura_fn(game, player))
        
    //     })

    //     //arsonist
    //     .push(|previous|{
    //         Box::new(move |game: &Game, player: PlayerIndex|game.players[player].doused || previous(game, player))
    //     });

    // println!("A: {}, B: {}, C: {}",
    //     sus_aura_fn.get()(&game, 0),
    //     sus_aura_fn.get()(&game, 1),
    //     sus_aura_fn.get()(&game, 2),
    // );




    // let mut player_a_sus = EventSourcePuller::<bool>::from_value(false);
    // let mut player_b_sus = EventSourcePuller::<bool>::from_value(false);
    // let mut player_c_sus = EventSourcePuller::<bool>::from_value(false);

    // struct Framer{player: PlayerIndex}
    // impl Framer {
    //     fn give_sus_aura(&self, game: &Game, player: PlayerIndex, previous: bool) -> bool {
    //         previous || game.players[player].framed
    //     }
    // }






}
