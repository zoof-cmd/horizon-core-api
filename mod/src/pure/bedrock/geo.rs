//! Parsing and validation of Bedrock geometry models.
use super::json::{self, Value};
use std::collections::{BTreeSet, HashMap};
use std::fmt;

/// A geometry model.
#[derive(Debug, Clone, PartialEq)]
pub struct Geometry {
    pub identifier: String,
    pub texture_width: f32,
    pub texture_height: f32,
    pub visible_bounds: Option<VisibleBounds>,
    pub bones: Vec<Bone>,
}
/// The optional visible bounding box.
#[derive(Debug, Clone, PartialEq)]
pub struct VisibleBounds {
    pub width: f32,
    pub height: f32,
    pub offset: [f32; 3],
}
/// A skeletal bone and its attached geometry.
#[derive(Debug, Clone, PartialEq)]
pub struct Bone {
    pub name: String,
    pub parent: Option<String>,
    pub pivot: [f32; 3],
    pub rotation: [f32; 3],
    pub mirror: bool,
    pub inflate: f32,
    pub cubes: Vec<Cube>,
    /// Explicit polygons; per-vertex normals must agree within each polygon.
    pub poly_mesh: Vec<Poly>,
    pub locators: Vec<(String, [f32; 3])>,
}
/// A mesh polygon with expanded position and UV indices.
#[derive(Debug, Clone, PartialEq)]
pub struct Poly {
    pub positions: Vec<[f32; 3]>,
    pub uvs: Vec<[f32; 2]>,
    pub normal: [f32; 3],
    pub normalized_uvs: bool,
}
/// A cube. Missing inflate and mirror values inherit from its bone.
#[derive(Debug, Clone, PartialEq)]
pub struct Cube {
    pub origin: [f32; 3],
    pub size: [f32; 3],
    pub inflate: Option<f32>,
    pub mirror: Option<bool>,
    pub pivot: Option<[f32; 3]>,
    pub rotation: Option<[f32; 3]>,
    pub uv: Uv,
}
impl Cube {
    /// The cube's minimum and maximum corners before inflation, with any negative extent normalised.
    pub fn bounds(&self) -> ([f32; 3], [f32; 3]) {
        let end = [0, 1, 2].map(|i| self.origin[i] + self.size[i]);
        ([0, 1, 2].map(|i| self.origin[i].min(end[i])), [0, 1, 2].map(|i| self.origin[i].max(end[i])))
    }
    /// Return inflate after applying bone inheritance.
    pub fn effective_inflate(&self, bone: &Bone) -> f32 {
        self.inflate.unwrap_or(bone.inflate)
    }
    /// Return mirror after applying bone inheritance.
    pub fn effective_mirror(&self, bone: &Bone) -> bool {
        self.mirror.unwrap_or(bone.mirror)
    }
}
/// Cube texture mapping.
#[derive(Debug, Clone, PartialEq)]
pub enum Uv {
    Box { offset: [f32; 2] },
    PerFace(Faces),
}
/// Optional texture mappings for each face.
#[derive(Debug, Clone, PartialEq)]
pub struct Faces {
    pub north: Option<Face>,
    pub south: Option<Face>,
    pub east: Option<Face>,
    pub west: Option<Face>,
    pub up: Option<Face>,
    pub down: Option<Face>,
}
/// A face texture mapping.
#[derive(Debug, Clone, PartialEq)]
pub struct Face {
    pub uv: [f32; 2],
    pub uv_size: [f32; 2],
    /// Clockwise quarter turns in degrees, as in GeckoLib's `UvFaceRotation`.
    pub uv_rotation: u16,
    pub material_instance: Option<String>,
}
/// An error at a JSON path, or a syntax error at a source position.
#[derive(Debug, Clone, PartialEq)]
pub struct GeoError {
    pub path: String,
    pub message: String,
}
impl fmt::Display for GeoError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}: {}", self.path, self.message)
    }
}
impl std::error::Error for GeoError {}
fn err(path: &str, message: &str) -> GeoError {
    GeoError {
        path: path.to_owned(),
        message: message.to_owned(),
    }
}
fn field<'a>(v: &'a Value, key: &str) -> Option<&'a Value> {
    if let Value::Object(o) = v {
        o.iter().find(|(k, _)| k == key).map(|(_, v)| v)
    } else {
        None
    }
}
fn object<'a>(v: &'a Value, p: &str) -> Result<&'a [(String, Value)], GeoError> {
    if let Value::Object(o) = v {
        Ok(o)
    } else {
        Err(err(p, "expected object"))
    }
}
fn array<'a>(v: &'a Value, p: &str) -> Result<&'a [Value], GeoError> {
    if let Value::Array(a) = v {
        Ok(a)
    } else {
        Err(err(p, "expected array"))
    }
}
fn required<'a>(v: &'a Value, k: &str, p: &str) -> Result<&'a Value, GeoError> {
    field(v, k).ok_or_else(|| err(&format!("{p}.{k}"), "missing required field"))
}
fn text(v: &Value, p: &str) -> Result<String, GeoError> {
    if let Value::String(s) = v {
        Ok(s.clone())
    } else {
        Err(err(p, "expected string"))
    }
}
fn number(v: &Value, p: &str) -> Result<f32, GeoError> {
    if let Value::Number(n) = v {
        let n = *n as f32;
        if n.is_finite() {
            return Ok(n);
        }
    }
    Err(err(p, "expected finite number"))
}
fn boolean(v: &Value, p: &str) -> Result<bool, GeoError> {
    if let Value::Bool(b) = v {
        Ok(*b)
    } else {
        Err(err(p, "expected boolean"))
    }
}
fn vecn<const N: usize>(v: &Value, p: &str) -> Result<[f32; N], GeoError> {
    let a = array(v, p)?;
    if a.len() != N {
        return Err(err(p, &format!("expected array of length {N}")));
    }
    let mut out = [0.; N];
    for (i, x) in a.iter().enumerate() {
        out[i] = number(x, &format!("{p}[{i}]"))?;
    }
    Ok(out)
}
fn optional<T>(
    v: &Value,
    k: &str,
    p: &str,
    f: impl FnOnce(&Value, &str) -> Result<T, GeoError>,
) -> Result<Option<T>, GeoError> {
    field(v, k).map(|x| f(x, &format!("{p}.{k}"))).transpose()
}
fn face(v: &Value, p: &str, default: [f32; 2]) -> Result<Face, GeoError> {
    object(v, p)?;
    let rotation = optional(v, "uv_rotation", p, number)?.unwrap_or(0.);
    if ![0., 90., 180., 270.].contains(&rotation) {
        return Err(err(&format!("{p}.uv_rotation"), "expected 0, 90, 180 or 270"));
    }
    Ok(Face {
        uv: vecn(required(v, "uv", p)?, &format!("{p}.uv"))?,
        uv_size: optional(v, "uv_size", p, vecn)?.unwrap_or(default),
        uv_rotation: rotation as u16,
        material_instance: optional(v, "material_instance", p, text)?,
    })
}
fn cube(v: &Value, p: &str) -> Result<Cube, GeoError> {
    object(v, p)?;
    // A negative extent spans from `origin + size` to `origin`; renderers use `Cube::bounds`.
    let size = optional(v, "size", p, vecn)?.unwrap_or([0.; 3]);
    let uv = match field(v, "uv") {
        None => Uv::Box { offset: [0.; 2] },
        Some(Value::Array(a)) => Uv::Box {
            offset: vecn(&Value::Array(a.clone()), &format!("{p}.uv"))?,
        },
        Some(u @ Value::Object(_)) => {
            let q = format!("{p}.uv");
            let get = |k: &str, d| optional(u, k, &q, |v, p| face(v, p, d));
            Uv::PerFace(Faces {
                north: get("north", [size[0], size[1]])?,
                south: get("south", [size[0], size[1]])?,
                east: get("east", [size[2], size[1]])?,
                west: get("west", [size[2], size[1]])?,
                up: get("up", [size[0], size[2]])?,
                down: get("down", [size[0], size[2]])?,
            })
        }
        Some(_) => return Err(err(&format!("{p}.uv"), "expected array or object")),
    };
    Ok(Cube {
        origin: optional(v, "origin", p, vecn)?.unwrap_or([0.; 3]),
        size,
        inflate: optional(v, "inflate", p, number)?,
        mirror: optional(v, "mirror", p, boolean)?,
        pivot: optional(v, "pivot", p, vecn)?,
        rotation: optional(v, "rotation", p, vecn)?,
        uv,
    })
}
fn bone(v: &Value, p: &str) -> Result<Bone, GeoError> {
    object(v, p)?;
    for k in ["texture_meshes"] {
        if field(v, k).is_some() {
            return Err(err(&format!("{p}.{k}"), "not supported"));
        }
    }
    let mut poly_mesh = Vec::new();
    if let Some(mesh) = field(v, "poly_mesh") {
        let q = format!("{p}.poly_mesh");
        object(mesh, &q)?;
        if let Some(format) = optional(mesh, "polys_format", &q, text)? {
            if format != "polys" {
                return Err(err(&format!("{q}.polys_format"), "only explicit polys are supported"));
            }
        }
        let normalized = optional(mesh, "normalized_uvs", &q, boolean)?.unwrap_or(true);
        let positions = array(required(mesh, "positions", &q)?, &format!("{q}.positions"))?;
        let normals = array(required(mesh, "normals", &q)?, &format!("{q}.normals"))?;
        let uvs = array(required(mesh, "uvs", &q)?, &format!("{q}.uvs"))?;
        let pp = format!("{q}.polys");
        for (i, poly) in array(required(mesh, "polys", &q)?, &pp)?.iter().enumerate() {
            let path = format!("{pp}[{i}]");
            let indices = array(poly, &path)?;
            if !(3..=4).contains(&indices.len()) {
                return Err(err(&path, "expected triangle or quad"));
            }
            let mut out = Poly { positions: Vec::new(), uvs: Vec::new(), normal: [0.; 3], normalized_uvs: normalized };
            for (j, entry) in indices.iter().enumerate() {
                let ip = format!("{path}[{j}]");
                let entries = array(entry, &ip)?;
                if entries.len() != 3 { return Err(err(&ip, "expected position, normal and UV indices")); }
                let index = |k: usize, limit: usize| -> Result<usize, GeoError> {
                    let n = number(&entries[k], &format!("{ip}[{k}]"))?;
                    if n < 0. || n.fract() != 0. || n as usize >= limit {
                        return Err(err(&format!("{ip}[{k}]"), "index out of bounds"));
                    }
                    Ok(n as usize)
                };
                let pos = index(0, positions.len())?;
                let norm = index(1, normals.len())?;
                let uv = index(2, uvs.len())?;
                let normal = vecn(&normals[norm], &format!("{q}.normals[{norm}]"))?;
                if j > 0 && normal != out.normal {
                    return Err(err(&ip, "per-vertex normals cannot be represented by ModelPart"));
                }
                out.normal = normal;
                out.positions.push(vecn(&positions[pos], &format!("{q}.positions[{pos}]"))?);
                out.uvs.push(vecn(&uvs[uv], &format!("{q}.uvs[{uv}]"))?);
            }
            poly_mesh.push(out);
        }
    }
    let mut cubes = Vec::new();
    if let Some(c) = field(v, "cubes") {
        let q = format!("{p}.cubes");
        for (i, c) in array(c, &q)?.iter().enumerate() {
            cubes.push(cube(c, &format!("{q}[{i}]"))?);
        }
    }
    let mut locators = Vec::new();
    if let Some(l) = field(v, "locators") {
        let q = format!("{p}.locators");
        for (name, value) in object(l, &q)? {
            let path = format!("{q}.{name}");
            let offset = if matches!(value, Value::Object(_)) {
                if let Some(r) = field(value, "rotation") {
                    let _: [f32; 3] = vecn(r, &format!("{path}.rotation"))?;
                }
                vecn(required(value, "offset", &path)?, &format!("{path}.offset"))?
            } else {
                vecn(value, &path)?
            };
            locators.push((name.clone(), offset));
        }
    }
    Ok(Bone {
        name: text(required(v, "name", p)?, &format!("{p}.name"))?,
        parent: optional(v, "parent", p, text)?,
        pivot: optional(v, "pivot", p, vecn)?.unwrap_or([0.; 3]),
        rotation: optional(v, "rotation", p, vecn)?.unwrap_or([0.; 3]),
        mirror: optional(v, "mirror", p, boolean)?.unwrap_or(false),
        inflate: optional(v, "inflate", p, number)?.unwrap_or(0.),
        cubes,
        poly_mesh,
        locators,
    })
}
impl Geometry {
    /// Return a stable topological ordering of bone indices.
    pub fn bones_parent_first(&self) -> Vec<usize> {
        let indices: HashMap<&str, usize> = self
            .bones
            .iter()
            .enumerate()
            .map(|(i, b)| (b.name.as_str(), i))
            .collect();
        let mut children = vec![Vec::new(); self.bones.len()];
        let mut degree = vec![0; self.bones.len()];
        for (i, b) in self.bones.iter().enumerate() {
            if let Some(&p) = b.parent.as_deref().and_then(|s| indices.get(s)) {
                children[p].push(i);
                degree[i] += 1;
            }
        }
        let mut ready: BTreeSet<usize> = degree
            .iter()
            .enumerate()
            .filter_map(|(i, d)| (*d == 0).then_some(i))
            .collect();
        let mut order = Vec::new();
        while let Some(i) = ready.pop_first() {
            order.push(i);
            for &c in &children[i] {
                degree[c] -= 1;
                if degree[c] == 0 {
                    ready.insert(c);
                }
            }
        }
        order
    }
    /// Find a model by its identifier.
    pub fn find<'a>(models: &'a [Geometry], identifier: &str) -> Option<&'a Geometry> {
        models.iter().find(|g| g.identifier == identifier)
    }
}
/// Find a model by its identifier.
pub fn find<'a>(models: &'a [Geometry], identifier: &str) -> Option<&'a Geometry> {
    Geometry::find(models, identifier)
}
fn geometry(v: &Value, p: &str, legacy_identifier: Option<&str>) -> Result<Geometry, GeoError> {
    object(v, p)?;
    let d = if legacy_identifier.is_some() { v } else { required(v, "description", p)? };
    let dp = if legacy_identifier.is_some() { p.to_owned() } else { format!("{p}.description") };
    object(d, &dp)?;
    let width = optional(d, "visible_bounds_width", &dp, number)?;
    let height = optional(d, "visible_bounds_height", &dp, number)?;
    let offset = optional(d, "visible_bounds_offset", &dp, vecn)?;
    let bounds = if width.is_some() || height.is_some() || offset.is_some() {
        Some(VisibleBounds {
            width: width.unwrap_or(0.),
            height: height.unwrap_or(0.),
            offset: offset.unwrap_or([0.; 3]),
        })
    } else {
        None
    };
    let mut bones = Vec::new();
    let bp = format!("{p}.bones");
    if let Some(b) = field(v, "bones") {
        for (i, b) in array(b, &bp)?.iter().enumerate() {
            bones.push(bone(b, &format!("{bp}[{i}]"))?);
        }
    }
    let mut names = HashMap::new();
    for (i, b) in bones.iter().enumerate() {
        if names.insert(b.name.as_str(), i).is_some() {
            return Err(err(&format!("{bp}[{i}].name"), "duplicate bone name"));
        }
    }
    for (i, b) in bones.iter().enumerate() {
        if let Some(parent) = &b.parent {
            if !names.contains_key(parent.as_str()) {
                return Err(err(
                    &format!("{bp}[{i}].parent"),
                    "parent bone does not exist",
                ));
            }
        }
    }
    let g = Geometry {
        identifier: match legacy_identifier {
            Some(id) => id.to_owned(),
            None => text(required(d, "identifier", &dp)?, &format!("{dp}.identifier"))?,
        },
        texture_width: optional(d, if legacy_identifier.is_some() { "texturewidth" } else { "texture_width" }, &dp, number)?.unwrap_or(64.),
        texture_height: optional(d, if legacy_identifier.is_some() { "textureheight" } else { "texture_height" }, &dp, number)?.unwrap_or(64.),
        visible_bounds: bounds,
        bones,
    };
    if g.bones_parent_first().len() != g.bones.len() {
        return Err(err(&bp, "bone hierarchy contains a cycle"));
    }
    Ok(g)
}
/// Parse geometry models from a Bedrock JSON document.
///
/// The 1.8.0 top-level `geometry.*` names and texture dimensions follow
/// Blockbench's `bedrock_old` importer.
pub fn parse_geo(input: &str) -> Result<Vec<Geometry>, GeoError> {
    let root = json::parse(input).map_err(|e| GeoError {
        path: format!("line {} column {}", e.line, e.column),
        message: e.message,
    })?;
    object(&root, "$")?;
    let version = text(
        field(&root, "format_version")
            .ok_or_else(|| err("format_version", "missing required field"))?,
        "format_version",
    )?;
    let parts: Vec<_> = version.split('.').collect();
    let parsed: Option<Vec<u32>> = parts.iter().map(|p| p.parse().ok()).collect();
    match parsed.as_deref() {
        Some([1, 8, 0]) => {
            let models: Vec<_> = object(&root, "$")?.iter()
                .filter(|(key, _)| key.starts_with("geometry."))
                .map(|(key, value)| geometry(value, key, Some(key)))
                .collect::<Result<_, _>>()?;
            if models.is_empty() {
                return Err(err("$", "missing geometry.* model"));
            }
            return Ok(models);
        }
        Some([major, minor, patch]) if (*major, *minor, *patch) >= (1, 12, 0) => (),
        Some([_, _, _]) => {
            return Err(err(
                "format_version",
                "legacy geometry format is not supported (requires 1.12.0 or newer)",
            ));
        }
        _ => return Err(err("format_version", "invalid version")),
    }
    let p = "minecraft:geometry";
    let list = field(&root, p).ok_or_else(|| err(p, "missing required field"))?;
    array(list, p)?
        .iter()
        .enumerate()
        .map(|(i, v)| geometry(v, &format!("{p}[{i}]"), None))
        .collect()
}
