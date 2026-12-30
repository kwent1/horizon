use crate::game::Game;
use horizon_core::random::RandomSource;
use mod_api::{Flow, Hooks, ModEntry, TurtleEggTrampleEvent};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};

/// `turtle_egg_trample` hears a mob's and an armor stand's landings and steps on turtle eggs, and
/// every egg stays while the mod cancels it.
#[test]
#[ignore = "daily"]
fn a_mod_keeps_turtle_eggs_under_a_mob_and_an_armor_stand() {
    type Asks = Arc<Mutex<Vec<(u32, [i32; 3], Option<f64>)>>>;
    #[derive(Default)]
    struct Keeper(Arc<AtomicBool>, Asks);
    #[mod_api::horizon_mod]
    impl Hooks for Keeper {
        fn turtle_egg_trample(
            &self,
            _: &dyn mod_api::LoopContext,
            event: &mut TurtleEggTrampleEvent,
        ) -> Flow {
            let mut asks = self.1.lock().unwrap();
            asks.push((
                event.entity.id(),
                [event.pos.x, event.pos.y, event.pos.z],
                event.distance,
            ));
            if self.0.load(Ordering::Relaxed) {
                Flow::Cancel
            } else {
                Flow::Continue
            }
        }
    }
    let (keep, asks) = (Arc::new(AtomicBool::new(true)), Asks::default());
    let keeper = Keeper(keep.clone(), asks.clone());
    crate::entry::install_client_hooks();
    mod_platform::testing::with_mods(
        vec![ModEntry::new("keeper", Box::new(keeper))].into(),
        || {
            let mut resources = None;
            let mut game = super::loaded_stand_game(&mut resources);
            // An open world's epoch, which the fixture's world was never given.
            Arc::make_mut(&mut game.loop_context).prediction_epoch = Some(1);
            // Each on its own patch of eggs, walled in.
            assert!(game.run_command("fill 0 199 0 15 203 15 stone"));
            assert!(game.run_command("fill 2 200 2 3 203 3 air"));
            assert!(game.run_command("fill 8 200 8 9 203 9 air"));
            assert!(game.run_command("fill 2 200 2 3 200 3 turtle_egg[eggs=4]"));
            assert!(game.run_command("fill 8 200 8 9 200 9 turtle_egg[eggs=4]"));
            assert!(game.run_command("summon minecraft:pig 3.0 202.5 3.0"));
            assert!(game.run_command("summon minecraft:armor_stand 9.0 202.5 9.0"));
            let pig = game.mobs[0].id;
            let stand = game.armor_stands[0].id;
            let egg = game.world.block(2, 200, 2);
            let whole = |game: &Game<'_>, at: i32| {
                [(0, 0), (0, 1), (1, 0), (1, 1)]
                    .iter()
                    .all(|(x, z)| game.world.block(at + x, 200, at + z) == egg)
            };
            // The level seed 0 first draws 0 of 3, so the stand's landing wins its roll.
            for _ in 0..20 {
                game.world.random.set_seed(0);
                game.tick_armor_stands().unwrap();
            }
            assert!(
                asks.lock().unwrap().iter().any(|(entity, pos, distance)| {
                    *entity == stand && pos[1] == 200 && distance.is_some_and(|d| d > 1.0)
                }),
                "{:?}",
                asks.lock().unwrap()
            );
            // The pig falls again until one of its landings wins the roll.
            let fell = || {
                let asks = asks.lock().unwrap();
                asks.iter().any(|ask| ask.0 == pig && ask.2.is_some())
            };
            for _ in 0..2000 {
                game.tick_mobs().unwrap();
                if fell() {
                    break;
                }
                if game.mobs[0].on_ground {
                    game.mobs[0].position.y += 1.5;
                    game.mobs[0].on_ground = false;
                }
            }
            assert!(fell(), "{:?}", asks.lock().unwrap());
            let stepped = |entity: u32| {
                let asks = asks.lock().unwrap();
                asks.iter().any(|ask| ask.0 == entity && ask.2.is_none())
            };
            let tick = |game: &mut Game<'_>, done: &dyn Fn(&Game<'_>) -> bool| {
                for _ in 0..5000 {
                    game.tick_mobs().unwrap();
                    game.tick_armor_stands().unwrap();
                    if done(game) {
                        return true;
                    }
                }
                false
            };
            assert!(tick(&mut game, &|_| stepped(pig) && stepped(stand)));
            assert!(whole(&game, 2) && whole(&game, 8), "every egg was kept");
            keep.store(false, Ordering::Relaxed);
            assert!(tick(&mut game, &|game| !whole(game, 2) && !whole(game, 8)));
        },
    );
}
