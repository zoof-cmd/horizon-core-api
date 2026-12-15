//! Renderer extension points that are not exposed by the current base port.
// TODO(Fork): ColorTextures — dynamic NativeImage/texture registration and
// destruction for generated per-dye textures (ru/boryacolors/client/ColorTextures.java).
// TODO(Fork): ColorMotion — inject dye_spin.json into BoryaModel.setupAnim and
// WalkerRenderer.setupRotations (ru/boryacolors/mixin/BoryaModelMixin.java and
// WalkerRendererMixin.java); the mcfriend port has no exposed renderer pose hook.
// TODO(Fork): SocialMotion — apply social.json frames to those model parts
// (ru/boryacolors/client/SocialMotion.java, BoryaModelMixin.setupAnim).
