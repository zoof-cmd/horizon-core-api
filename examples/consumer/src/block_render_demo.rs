//! Place hca_consumer:pig_plinth to see a miniature nod on the top face.
use horizon_core_api::bedrock;
use horizon_core_api::block_entity::BlockEntityType;
use horizon_core_api::block_render::BlockEntityRenderers;
use horizon_core_api::geckolib::{AnimatableManager, AnimationController, BlockInstanceCache,
    BlockTriggerChannel, GeoBlockEntity, GeoBlockRenderer, RawAnimation};
use horizon_core_api::network::PayloadId;
use mod_api::{Compound, Registrar};
use std::sync::OnceLock;

struct PigPlinth;
static PLINTH: PigPlinth = PigPlinth;

impl GeoBlockEntity for PigPlinth {
    fn register_controllers(&self, manager: &mut AnimatableManager) {
        manager.add(AnimationController::new("head", 0, |state| {
            state.set_and_continue(RawAnimation::begin().then_loop("nod"))
        }).triggerable_anim("spin", RawAnimation::begin().then_play("spin")));
    }
    fn get_animatable_instance_cache(&self) -> &BlockInstanceCache {
        static CACHE: OnceLock<BlockInstanceCache> = OnceLock::new();
        CACHE.get_or_init(BlockInstanceCache::default)
    }
}

pub fn register(r: &mut dyn Registrar) {
    let _channel = BlockTriggerChannel::register(r, PayloadId("hca_consumer:plinth".into()), &PLINTH);
    let kind = BlockEntityType::Builder::of(|_| Some(Compound::new()), &["pig_plinth"])
        .build(r, "pig_plinth").expect("register pig plinth");
    BlockEntityRenderers::new(r).register(&kind, || {
        let geo = bedrock::geo::parse_geo(include_str!("../assets/hca_consumer/geo/hca_pig.geo.json"))
            .expect("bundled pig geometry");
        let animations = bedrock::animation::parse(include_str!("../assets/hca_consumer/animations/hca_pig.animation.json"))
            .expect("bundled pig animations");
        let mut renderer = GeoBlockRenderer::new(&PLINTH, geo.first().expect("pig geometry"),
            animations, "entity/pig/pig_temperate").expect("bake pig");
        renderer.origin = [0.5, 1., 0.5];
        renderer.scale = 0.5;
        renderer
    }).expect("register pig plinth renderer");
}
