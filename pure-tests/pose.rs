use horizon_core_api_pure::pose::{Axis, PoseStack};
use horizon_core_api_pure::pose::Quaternionf;
use horizon_core_api_pure::render_primitives::{BufferError, LightTexture, MultiBufferSource, OverlayTexture, RenderType, line_box};
fn close(a:[f32;3],b:[f32;3]) { for i in 0..3 { assert!((a[i]-b[i]).abs()<1e-5, "{a:?} != {b:?}"); } }
#[test]
fn quaternion_axis_angle_matches_matrix() {
    for q in [
        Quaternionf { x:1.,y:2.,z:3.,w:4. },
        Quaternionf { x:-1.,y:-2.,z:-3.,w:-4. },
        Quaternionf { x:0.,y:0.,z:0.,w:-1. },
        Quaternionf { x:1.0e-20,y:2.0e-20,z:0.,w:1. },
    ] {
        let (normalized, axis, degrees) = q.normalized_axis_angle().unwrap();
        let (s,w) = (degrees.to_radians()/2.).sin_cos();
        let rebuilt = Quaternionf { x:axis[0]*s,y:axis[1]*s,z:axis[2]*s,w };
        for p in [[1.,0.,0.],[0.,1.,0.],[0.,0.,1.]] {
            close(normalized.matrix().transform_point(p), rebuilt.matrix().transform_point(p));
        }
    }
    assert!(Quaternionf { x:0.,y:0.,z:0.,w:0. }.normalized_axis_angle().is_none());
    assert!(Quaternionf { x:f32::NAN,y:0.,z:0.,w:1. }.normalized_axis_angle().is_none());
}
#[test]
fn post_multiplication_and_stack_restore() {
    let mut p=PoseStack::new(); p.translate(3.,0.,0.); p.mul_pose(Axis::YP.rotation_degrees(90.));
    close(p.last().pose().transform_point([1.,0.,0.]),[3.,0.,-1.]);
    p.push_pose(); p.scale(2.,3.,4.); close(p.last().pose().transform_point([1.,0.,0.]),[3.,0.,-2.]);
    assert!(p.pop_pose()); close(p.last().pose().transform_point([1.,0.,0.]),[3.,0.,-1.]);
    assert!(!p.pop_pose());
    let mut reverse=PoseStack::new(); reverse.mul_pose(Axis::YP.rotation_degrees(90.)); reverse.translate(3.,0.,0.);
    close(reverse.last().pose().transform_point([1.,0.,0.]),[0.,0.,-4.]);
}
#[test]
fn lighting_constants_and_twelve_edges() {
    assert_eq!(LightTexture::pack(15,15),LightTexture::FULL_BRIGHT);
    assert_eq!(LightTexture::pack(2,3),0x00300020);
    assert_eq!(OverlayTexture::pack(0,10),OverlayTexture::NO_OVERLAY);
    let lines = line_box([0.,0.,0.],[1.,2.,3.]);
    assert_eq!(lines.len(),12);
    for (a,b) in lines { assert_eq!((0..3).filter(|&i| a[i] != b[i]).count(),1); }
}
#[test]
fn vertex_lines_transform_and_refuse_unrepresentable_attributes() {
    let mut pose=PoseStack::new(); pose.translate(2.,3.,4.);
    let mut b=MultiBufferSource::new(RenderType::lines());
    b.get_buffer().add_vertex(&pose.last().pose(),0.,0.,0.).set_color(0xff123456);
    assert_eq!(b.lines(),Err(BufferError::IncompleteLine));
    b.get_buffer().add_vertex(&pose.last().pose(),1.,0.,0.).set_color(0xff123456);
    assert_eq!(b.lines().unwrap(), vec![([2.,3.,4.],[3.,3.,4.],0xff123456)]);
    b.get_buffer().set_uv(0.,0.);
    assert_eq!(b.lines(),Err(BufferError::UnsupportedAttributes));
    assert!(MultiBufferSource::new(RenderType::entity_solid()).lines().is_err());
}
#[test]
fn normals_use_inverse_transpose_and_singular_is_explicit() {
    let mut p=PoseStack::new(); p.mul_pose(Axis::ZP.rotation_degrees(90.)); p.scale(2.,3.,4.);
    close(p.last().normal().unwrap().transform([1.,0.,0.]),[0.,0.5,0.]);
    p.scale(0.,1.,1.); assert!(p.last().normal().is_none());
    let mut negative=PoseStack::new(); negative.mul_pose(Axis::YN.rotation_degrees(90.));
    close(negative.last().pose().transform_point([1.,0.,0.]),[0.,0.,1.]);
}
