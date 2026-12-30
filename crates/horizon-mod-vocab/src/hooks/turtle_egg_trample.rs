//! The `turtle_egg_trample` hook: declarations the mod API generator reads (see `hooks/mod.rs`).

pub trait Hooks {
    /// Called on the server when an entity's step or landing is about to break a turtle egg, once
    /// vanilla's own checks (`TurtleEggBlock.canDestroyEgg`: spawn protection, mob griefing) and
    /// its roll have passed. `entity` is the player, mob or armor stand, `state` the eggs as they
    /// are, and `distance` how far it fell, or `None` when it only stepped on them. Set `cancel`
    /// and the eggs stay as they are, with no sound, particles or game event; the entity still
    /// takes its fall damage. For a player it is told before `entity_change_block_pre`, which
    /// isn't asked about eggs this one kept. A zombie that breaks eggs on purpose isn't trampling: that is
    /// `can_entity_destroy`. It is given the loop `context` of the side that ticks the entity, and
    /// fires inside the tick's own movement, so it takes no `Host`.
    #[hook(
        side = "server",
        contract = "cancel",
        out = "cancel",
        context = "loop",
        neoforge = "none (NeoForge's trample event is only for farmland)",
        cancellable = true,
        target = "horizon_client_lib::landing::native_turtle_egg_trample"
    )]
    fn turtle_egg_trample();
}
