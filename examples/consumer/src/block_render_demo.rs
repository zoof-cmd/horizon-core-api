//! Place hca_consumer:pig_plinth to see a static miniature on the top face.
use horizon_core_api::bedrock;
use horizon_core_api::block_entity::BlockEntityType;
use horizon_core_api::block_render::{BlockEntityRenderer, BlockEntityRenderers, RenderBlockEntity, draw_bedrock_model};
use mod_api::{BlockEntityDrawContext, Compound, ModelPart, Registrar};

struct PigPlinth(ModelPart);

impl BlockEntityRenderer for PigPlinth {
    fn render(&self, _: RenderBlockEntity<'_>, _: f32, draw: &mut dyn BlockEntityDrawContext, _: u32) {
        draw_bedrock_model(draw, &self.0, "entity/pig/pig_temperate", [0.5, 1.0, 0.5], 0.5, 0xffffff);
    }
}

pub fn register(r: &mut dyn Registrar) {
    let kind = BlockEntityType::Builder::of(|_| Some(Compound::new()), &["pig_plinth"])
        .build(r, "pig_plinth").expect("register pig plinth");
    BlockEntityRenderers::new(r).register(&kind, || {
        let geo = bedrock::geo::parse_geo(include_str!("../assets/hca_consumer/geo/hca_pig.geo.json"))
            .expect("bundled pig geometry");
        PigPlinth(bedrock::bake_model(geo.first().expect("pig geometry")).expect("bake pig"))
    }).expect("register pig plinth renderer");
}
