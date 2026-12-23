//! Kit families (`data/culture/kits.json`, M5 plan D7): what a culture builds with.
//!
//! Each family names the cultures it serves, its era and climate, its materials (each a wall
//! and a roof [`Surface`] with tints, keyed by the layout's material names) and its forms, and
//! cites its references. [`KitTable::kits`] is the core's culture-to-kit lookup
//! ([`timefly_core::settlement::Kits`]): a family's index is its [`KitId`], and a culture no
//! family names takes the table's default.

use timefly_core::settlement::layout::{
    MATERIAL_BAKED_BRICK, MATERIAL_MONUMENT, MATERIAL_MUD_BRICK, MATERIAL_REED, MATERIAL_STONE,
};
use timefly_core::settlement::{Climate, FormId, KitId, Kits, MaterialId};
use timefly_core::table_read::{Fault, ReadError, list, text as string};

use crate::meshes::{FORMS, form_index, mesh_index};
use crate::textures::Surface;

/// The layout's materials (`timefly_core::settlement::layout`), by their `kits.json` names.
pub const MATERIAL_NAMES: [(MaterialId, &str); 3] = [
    (MATERIAL_BAKED_BRICK, "baked_brick"),
    (MATERIAL_MUD_BRICK, "mud_brick"),
    (MATERIAL_REED, "reed"),
];
/// The materials a family may name besides those (`kits.json`'s "monument": a carved stone
/// monument's stone, or concrete and glass; "dressed_stone": an early tower's pale stone); a
/// family that doesn't draws each as its baked brick.
pub const OPTIONAL_MATERIALS: [(MaterialId, &str); 2] = [
    (MATERIAL_MONUMENT, "monument"),
    (MATERIAL_STONE, "dressed_stone"),
];
/// The most materials a kit has (the shader's table holds this many, each a wall and a roof).
pub const MAX_KIT_MATERIALS: usize = 5;

/// One material of a kit: its wall and roof surfaces and their tints (multiplying the
/// surface's palette colour).
#[derive(Clone, Debug, PartialEq)]
pub struct KitMaterial {
    pub id: MaterialId,
    /// What its walls show on the block tier's box, past the full meshes' range ([`Facade`]).
    pub facade: Facade,
    pub wall: Surface,
    pub roof: Surface,
    pub wall_tint: [f32; 3],
    pub roof_tint: [f32; 3],
}

/// Modern window patterns shared by the detailed walls and the distant
/// boxes. Other kits keep the openings marked on their meshes.
#[derive(Copy, Clone, Debug, Default, PartialEq, Eq)]
pub enum Facade {
    /// The wall's colour alone.
    #[default]
    Plain = 0,
    /// A window to each room on every floor (`"windows"`: present-day brick).
    Windows = 1,
    /// A glass curtain wall on a tower, windows on a lower building (`"glazed"`: concrete and
    /// glass).
    Glazed = 2,
    /// Only on houses. Garages and sheds can use the same siding.
    House = 3,
}

impl Facade {
    fn from_name(name: &str) -> Option<Facade> {
        match name {
            "plain" => Some(Facade::Plain),
            "windows" => Some(Facade::Windows),
            "glazed" => Some(Facade::Glazed),
            "house" => Some(Facade::House),
            _ => None,
        }
    }
}

/// A kit family.
#[derive(Clone, Debug, PartialEq)]
pub struct KitFamily {
    pub id: String,
    pub name: String,
    pub cultures: Vec<String>,
    /// Its era, years BCE (start, end).
    pub era_bce: (f64, f64),
    pub materials: Vec<KitMaterial>,
    /// Its forms' names (`courtyard_house`, `house`, `shelter`, `stepped`, `mound`).
    pub forms: Vec<String>,
    /// The mesh ([`crate::meshes::MESHES`] index) each layout form is drawn with,
    /// by form ([`FORMS`] order) and [`Climate`]: the form's own unless `meshes` names another.
    pub meshes: [[u16; 3]; FORMS.len()],
    pub references: Vec<String>,
}

impl KitFamily {
    /// The mesh a building of `form` is drawn with in `climate`.
    pub fn mesh(&self, form: FormId, climate: Climate) -> u16 {
        let c = Climate::ALL.iter().position(|&k| k == climate).unwrap_or(1);
        if let Some(design) = timefly_core::settlement::architecture::Design::from_form(form) {
            return super::meshes::regional_index(design);
        }
        self.meshes[form_index(form)][c]
    }

    /// The material `id`, or the family's first for an unknown one.
    pub fn material(&self, id: MaterialId) -> &KitMaterial {
        self.materials
            .iter()
            .find(|m| m.id == id)
            .unwrap_or(&self.materials[0])
    }
}

/// The parsed table: its families and the culture lookup.
#[derive(Clone, Debug, PartialEq)]
pub struct KitTable {
    pub families: Vec<KitFamily>,
    pub kits: Kits,
}

impl KitTable {
    /// The family of `kit` (the default's for an unknown id).
    pub fn family(&self, kit: KitId) -> &KitFamily {
        self.families
            .get(usize::from(kit.0))
            .unwrap_or(&self.families[usize::from(self.kits.default.0)])
    }
}

fn tint(m: &serde_json::Value, key: &'static str) -> Result<[f32; 3], Fault> {
    let [r, g, b] = list(m, key)? else {
        return Err(Fault::rule(format!("{key}: not three numbers")));
    };
    // Slate drawn with the clay tile's layer takes its blue past 3.
    let part = |x: &serde_json::Value| {
        x.as_f64()
            .filter(|x| (0.0..=4.0).contains(x))
            .map(|x| x as f32)
            .ok_or_else(|| Fault::rule(format!("{key}: a tint out of 0–4")))
    };
    Ok([part(r)?, part(g)?, part(b)?])
}

/// Parses `kits.json`: every family needs an id, cultures, an era (start before end, BCE),
/// every layout material with known surfaces, forms and at least one reference; the default
/// must name a family.
pub fn kits_from_json(text: &str) -> Result<KitTable, ReadError> {
    let v: serde_json::Value = serde_json::from_str(text)?;
    let families = list(&v, "families")?
        .iter()
        .map(family_from_json)
        .collect::<Result<Vec<_>, _>>()?;
    let default = string(&v, "default")?;
    let index = families
        .iter()
        .position(|f| f.id == default)
        .ok_or_else(|| Fault::Unknown {
            field: "default",
            name: default.to_owned(),
        })?;
    let by_culture = families
        .iter()
        .enumerate()
        .flat_map(|(k, f)| f.cultures.iter().map(move |c| (c.clone(), KitId(k as u16))))
        .collect();
    let by_family = families
        .iter()
        .enumerate()
        .map(|(k, f)| (f.id.clone(), KitId(k as u16)))
        .collect();
    Ok(KitTable {
        kits: Kits::new(KitId(index as u16), by_culture).with_families(by_family),
        families,
    })
}

/// One family of `kits.json` (see [`kits_from_json`]).
fn family_from_json(f: &serde_json::Value) -> Result<KitFamily, ReadError> {
    let id = string(f, "id")?.to_string();
    known_family_from_json(&id, f).map_err(|e| e.within(&id))
}

/// Family `id`'s fields.
fn known_family_from_json(id: &str, f: &serde_json::Value) -> Result<KitFamily, ReadError> {
    let strings = |key: &'static str| -> Result<Vec<String>, Fault> {
        list(f, key)?
            .iter()
            .map(|c| c.as_str().map(str::to_string).ok_or(Fault::Missing(key)))
            .collect()
    };
    let cultures = strings("cultures")?;
    let references = strings("references")?;
    if references.is_empty() {
        return Err(Fault::Missing("references").into());
    }
    let era_bce = era_from_json(&f["era_bce"])?;
    let materials = materials_from_json(&f["materials"])?;
    let meshes = meshes_from_json(&f["meshes"]).map_err(|e| e.within("meshes"))?;
    let forms: Vec<String> = f["forms"]
        .as_object()
        .ok_or(Fault::Missing("forms"))?
        .keys()
        .cloned()
        .collect();
    Ok(KitFamily {
        id: id.to_string(),
        name: f["name"].as_str().unwrap_or(id).to_string(),
        cultures,
        era_bce,
        materials,
        forms,
        meshes,
        references,
    })
}

/// A family's era (start, end) in years BCE: two numbers, the start no later than the end.
fn era_from_json(era: &serde_json::Value) -> Result<(f64, f64), Fault> {
    let (Some(start), Some(end)) = (era[0].as_f64(), era[1].as_f64()) else {
        return Err(Fault::Missing("era_bce"));
    };
    if start < end {
        return Err(Fault::Order("the era's start and end"));
    }
    Ok((start, end))
}

/// A family's materials: every layout material, and each optional one, named or else a copy of
/// the first under its id.
fn materials_from_json(m: &serde_json::Value) -> Result<Vec<KitMaterial>, ReadError> {
    let read = |mid, name: &str| {
        material_from_json(mid, &m[name]).map_err(|f| f.at(format_args!("material {name}")))
    };
    let mut materials = MATERIAL_NAMES
        .into_iter()
        .map(|(mid, name)| read(mid, name))
        .collect::<Result<Vec<_>, _>>()?;
    for (optional, name) in OPTIONAL_MATERIALS {
        let material = if m[name].is_object() {
            read(optional, name)?
        } else {
            KitMaterial {
                id: optional,
                ..materials[0].clone()
            }
        };
        materials.push(material);
    }
    Ok(materials)
}

/// Material `mid`: its known wall and roof surfaces, facade (plain when not named) and tints.
fn material_from_json(mid: MaterialId, m: &serde_json::Value) -> Result<KitMaterial, Fault> {
    let surface = |field: &'static str| {
        let name = string(m, field)?;
        Surface::from_name(name).ok_or_else(|| Fault::Unknown {
            field,
            name: name.to_owned(),
        })
    };
    let facade = match m["facade"].as_str() {
        None => Facade::Plain,
        Some(f) => Facade::from_name(f).ok_or_else(|| Fault::Unknown {
            field: "facade",
            name: f.to_owned(),
        })?,
    };
    Ok(KitMaterial {
        id: mid,
        facade,
        wall: surface("wall")?,
        roof: surface("roof")?,
        wall_tint: tint(m, "wall_tint")?,
        roof_tint: tint(m, "roof_tint")?,
    })
}

/// Each form's mesh per climate: its own, unless `meshes` names one (for every climate, or one
/// each).
fn meshes_from_json(named: &serde_json::Value) -> Result<[[u16; 3]; FORMS.len()], ReadError> {
    let mut meshes: [[u16; 3]; FORMS.len()] = std::array::from_fn(|k| [k as u16; 3]);
    let Some(named) = named.as_object() else {
        return Ok(meshes);
    };
    for (form, choice) in named {
        let k = FORMS
            .iter()
            .position(|&id| mesh_index(form) == Some(form_index(id)))
            .ok_or_else(|| Fault::Unknown {
                field: "form",
                name: form.clone(),
            })?;
        meshes[k] = form_meshes(choice).map_err(|f| f.at(form))?;
    }
    Ok(meshes)
}

/// One form's mesh per climate: one name for all, or a name each.
fn form_meshes(choice: &serde_json::Value) -> Result<[u16; 3], Fault> {
    let pick = |name: &str| {
        mesh_index(name)
            .map(|m| m as u16)
            .ok_or_else(|| Fault::Unknown {
                field: "mesh",
                name: name.to_owned(),
            })
    };
    if let Some(name) = choice.as_str() {
        return Ok([pick(name)?; 3]);
    }
    let mut out = [0; 3];
    for (o, c) in out.iter_mut().zip(Climate::ALL) {
        *o = pick(string(choice, c.name())?)?;
    }
    Ok(out)
}

/// The shipped table (`data/culture/kits.json`), parsed once.
pub fn shipped_kits() -> &'static KitTable {
    static TABLE: std::sync::OnceLock<KitTable> = std::sync::OnceLock::new();
    TABLE.get_or_init(|| {
        kits_from_json(include_str!("../../../data/culture/kits.json"))
            .expect("the shipped kit table")
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_shipped_table_holds_the_indus_family() {
        let t = shipped_kits();
        let indus = t.family(t.kits.for_culture(Some("Harappan")));
        assert_eq!(indus.id, "indus");
        assert_eq!(indus.era_bce, (2600.0, 1900.0));
        // Baked brick under mud plaster in the towns, reed and thatch for shelters.
        let brick = indus.material(MATERIAL_BAKED_BRICK);
        assert_eq!(
            (brick.wall, brick.roof),
            (Surface::BakedBrick, Surface::MudPlaster)
        );
        let reed = indus.material(MATERIAL_REED);
        assert_eq!((reed.wall, reed.roof), (Surface::Reed, Surface::Thatch));
        for form in ["courtyard_house", "house", "shelter", "stepped", "mound"] {
            assert!(indus.forms.iter().any(|f| f == form), "{form}");
        }
        for cited in [
            "Kenoyer",
            "Possehl",
            "Mohenjo-daro",
            "Harappa",
            "Lothal",
            "Dholavira",
        ] {
            assert!(
                indus.references.iter().any(|r| r.contains(cited)),
                "{cited}"
            );
        }
        // An unknown culture takes the default, and so does a family not built yet.
        assert_eq!(t.kits.for_culture(Some("Minoan")), t.kits.default);
        assert_eq!(
            t.kits.for_family("indus"),
            t.kits.for_culture(Some("Harappan"))
        );
        assert_eq!(t.kits.for_family("nowhere"), t.kits.default);
        assert!(MATERIAL_NAMES.len() <= MAX_KIT_MATERIALS);
    }

    #[test]
    fn the_camps_draw_each_climates_shelter() {
        let t = shipped_kits();
        let camps = t.family(t.kits.for_family("camps"));
        assert_eq!(camps.id, "camps");
        let mesh = |form, climate| crate::meshes::MESHES[usize::from(camps.mesh(form, climate))];
        use timefly_core::settlement::layout::{FORM_HOUSE, FORM_SHELTER, FORM_STEPPED};
        assert_eq!(mesh(FORM_SHELTER, Climate::Cold), "hide_tent");
        assert_eq!(mesh(FORM_SHELTER, Climate::Temperate), "pit_house");
        assert_eq!(mesh(FORM_SHELTER, Climate::Warm), "brush_hut");
        // A forager band's hamlet builds the same shelters, and a form it doesn't name keeps
        // its own mesh.
        assert_eq!(mesh(FORM_HOUSE, Climate::Warm), "brush_hut");
        assert_eq!(mesh(FORM_STEPPED, Climate::Cold), "stepped");
        // Tents of hide, huts and pit houses under thatch.
        let reed = camps.material(MATERIAL_REED);
        assert_eq!((reed.wall, reed.roof), (Surface::Hide, Surface::Thatch));
        // The Indus family draws each form as itself.
        let indus = t.family(t.kits.for_family("indus"));
        assert_eq!(indus.mesh(FORM_SHELTER, Climate::Cold), 2);
    }

    #[test]
    fn the_near_east_builds_in_mud_and_baked_brick() {
        let t = shipped_kits();
        let id = t.kits.for_family("near-east-mud-brick");
        assert_ne!(id, t.kits.default);
        let ne = t.family(id);
        // Sun-dried brick under mud plaster, kiln brick for the temples and better houses,
        // reed huts in the marshes.
        let mud = ne.material(MATERIAL_MUD_BRICK);
        assert_eq!(
            (mud.wall, mud.roof),
            (Surface::MudPlaster, Surface::MudPlaster)
        );
        let brick = ne.material(MATERIAL_BAKED_BRICK);
        assert_eq!(brick.wall, Surface::BakedBrick);
        let reed = ne.material(MATERIAL_REED);
        assert_eq!((reed.wall, reed.roof), (Surface::Reed, Surface::Reed));
        for form in ["courtyard_house", "house", "shelter", "stepped"] {
            assert!(ne.forms.iter().any(|f| f == form), "{form}");
        }
        for cited in ["Postgate", "Woolley", "Moorey"] {
            assert!(ne.references.iter().any(|r| r.contains(cited)), "{cited}");
        }
    }

    #[test]
    fn egypt_builds_in_dark_nile_mud_and_whitewash() {
        let t = shipped_kits();
        let id = t.kits.for_family("egyptian-mud-brick");
        assert_ne!(id, t.kits.default);
        let eg = t.family(id);
        // The better houses whitewashed; village houses of dark silt brick under mud plaster,
        // darker than the Near East's alluvium.
        let better = eg.material(MATERIAL_BAKED_BRICK);
        assert_eq!(
            (better.wall, better.roof),
            (Surface::Whitewash, Surface::MudPlaster)
        );
        let mud = eg.material(MATERIAL_MUD_BRICK);
        let ne = t.family(t.kits.for_family("near-east-mud-brick"));
        let ne_mud = ne.material(MATERIAL_MUD_BRICK);
        assert_eq!(mud.wall, Surface::MudPlaster);
        assert!(mud.wall_tint.iter().sum::<f32>() < ne_mud.wall_tint.iter().sum::<f32>());
        for cited in ["Kemp", "Bruyère", "Edwards"] {
            assert!(eg.references.iter().any(|r| r.contains(cited)), "{cited}");
        }
    }

    #[test]
    fn the_mediterranean_builds_stone_under_tile() {
        let t = shipped_kits();
        let id = t.kits.for_family("mediterranean-stone");
        assert_ne!(id, t.kits.default);
        let med = t.family(id);
        let town = med.material(MATERIAL_BAKED_BRICK);
        assert_eq!((town.wall, town.roof), (Surface::Stone, Surface::RoofTile));
        let village = med.material(MATERIAL_MUD_BRICK);
        assert_eq!(
            (village.wall, village.roof),
            (Surface::Whitewash, Surface::RoofTile)
        );
        // Houses under a gable of tile; courtyard houses keep their flat terrace.
        use timefly_core::settlement::layout::{FORM_COURTYARD_HOUSE, FORM_HOUSE};
        let mesh = |form| crate::meshes::MESHES[usize::from(med.mesh(form, Climate::Warm))];
        assert_eq!(mesh(FORM_HOUSE), "gabled_house");
        assert_eq!(mesh(FORM_COURTYARD_HOUSE), "courtyard_house");
        for cited in ["Broodbank", "Olynthus", "Pompeii"] {
            assert!(med.references.iter().any(|r| r.contains(cited)), "{cited}");
        }
    }

    #[test]
    fn europe_builds_timber_and_daub_under_steep_thatch() {
        let t = shipped_kits();
        let id = t.kits.for_family("european-timber");
        assert_ne!(id, t.kits.default);
        let eu = t.family(id);
        let village = eu.material(MATERIAL_MUD_BRICK);
        assert_eq!(
            (village.wall, village.roof),
            (Surface::MudPlaster, Surface::Thatch)
        );
        let long = eu.material(MATERIAL_REED);
        assert_eq!((long.wall, long.roof), (Surface::Timber, Surface::Thatch));
        let town = eu.material(MATERIAL_BAKED_BRICK);
        assert_eq!(town.roof, Surface::RoofTile);
        // Cottages and the Linear Pottery longhouses under the same steep gable.
        use timefly_core::settlement::layout::{FORM_HOUSE, FORM_SHELTER};
        for form in [FORM_HOUSE, FORM_SHELTER] {
            let m = crate::meshes::MESHES[usize::from(eu.mesh(form, Climate::Temperate))];
            assert_eq!(m, "thatched_house");
        }
        for cited in ["Bickle", "Grenville", "Brunskill"] {
            assert!(eu.references.iter().any(|r| r.contains(cited)), "{cited}");
        }
    }

    #[test]
    fn china_builds_grey_brick_and_tile_loess_and_thatch() {
        let t = shipped_kits();
        let id = t.kits.for_family("chinese-earth-timber");
        assert_ne!(id, t.kits.default);
        let cn = t.family(id);
        let town = cn.material(MATERIAL_BAKED_BRICK);
        assert_eq!(
            (town.wall, town.roof),
            (Surface::BakedBrick, Surface::RoofTile)
        );
        // Grey tile: the terracotta palette tinted toward blue.
        let tile = Surface::RoofTile.palette();
        let grey: Vec<f32> = (0..3)
            .map(|k| f32::from(tile[k]) * town.roof_tint[k])
            .collect();
        assert!((grey[0] - grey[2]).abs() < 10.0, "{grey:?}");
        let village = cn.material(MATERIAL_MUD_BRICK);
        assert_eq!(
            (village.wall, village.roof),
            (Surface::MudPlaster, Surface::Thatch)
        );
        // Halls under tile; the first farmers' half-sunken houses.
        use timefly_core::settlement::layout::{FORM_HOUSE, FORM_SHELTER};
        let mesh = |form| crate::meshes::MESHES[usize::from(cn.mesh(form, Climate::Temperate))];
        assert_eq!(mesh(FORM_HOUSE), "gabled_house");
        assert_eq!(mesh(FORM_SHELTER), "pit_house");
        for cited in ["Liu", "Steinhardt", "Knapp"] {
            assert!(cn.references.iter().any(|r| r.contains(cited)), "{cited}");
        }
    }

    #[test]
    fn africa_builds_round_houses_under_conical_thatch() {
        let t = shipped_kits();
        let id = t.kits.for_family("african-round-house");
        assert_ne!(id, t.kits.default);
        let af = t.family(id);
        let village = af.material(MATERIAL_MUD_BRICK);
        assert_eq!(
            (village.wall, village.roof),
            (Surface::MudPlaster, Surface::Thatch)
        );
        use timefly_core::settlement::layout::{FORM_HOUSE, FORM_SHELTER};
        let mesh = |form| crate::meshes::MESHES[usize::from(af.mesh(form, Climate::Warm))];
        assert_eq!(mesh(FORM_HOUSE), "round_house");
        // The ring villages' shelters too (Mapungubwe's homesteads round the byre).
        assert_eq!(mesh(FORM_SHELTER), "round_house");
        for cited in ["Denyer", "Jenné-jeno", "Huffman"] {
            assert!(af.references.iter().any(|r| r.contains(cited)), "{cited}");
        }
    }

    #[test]
    fn the_americas_build_stone_and_adobe_round_pyramids() {
        let t = shipped_kits();
        let id = t.kits.for_family("american-adobe-stone");
        assert_ne!(id, t.kits.default);
        let am = t.family(id);
        let elite = am.material(MATERIAL_BAKED_BRICK);
        assert_eq!(
            (elite.wall, elite.roof),
            (Surface::Stone, Surface::MudPlaster)
        );
        let village = am.material(MATERIAL_MUD_BRICK);
        assert_eq!(
            (village.wall, village.roof),
            (Surface::MudPlaster, Surface::Thatch)
        );
        use timefly_core::settlement::layout::{FORM_HOUSE, FORM_STEPPED};
        let mesh = |form| crate::meshes::MESHES[usize::from(am.mesh(form, Climate::Warm))];
        assert_eq!(mesh(FORM_HOUSE), "thatched_house");
        assert_eq!(mesh(FORM_STEPPED), "stepped");
        for cited in ["Evans", "Moseley", "Teotihuacan"] {
            assert!(am.references.iter().any(|r| r.contains(cited)), "{cited}");
        }
    }

    #[test]
    fn north_america_builds_for_each_climate() {
        let t = shipped_kits();
        let id = t.kits.for_family("north-american");
        assert_ne!(id, t.kits.default);
        let na = t.family(id);
        use timefly_core::settlement::layout::{FORM_HOUSE, FORM_SHELTER};
        let mesh = |form, c| crate::meshes::MESHES[usize::from(na.mesh(form, c))];
        // Longhouses in the eastern woods, pueblos on the Colorado Plateau's steppe (cold) and
        // in the Sonoran desert (warm).
        assert_eq!(mesh(FORM_HOUSE, Climate::Cold), "house");
        assert_eq!(mesh(FORM_HOUSE, Climate::Temperate), "thatched_house");
        assert_eq!(mesh(FORM_HOUSE, Climate::Warm), "house");
        // Tipis, wigwams and wickiups.
        assert_eq!(mesh(FORM_SHELTER, Climate::Cold), "hide_tent");
        assert_eq!(mesh(FORM_SHELTER, Climate::Temperate), "brush_hut");
        for cited in ["Nabokov", "Chaco", "Cahokia"] {
            assert!(na.references.iter().any(|r| r.contains(cited)), "{cited}");
        }
    }

    #[test]
    fn the_steppe_lives_in_felt_yurts() {
        let t = shipped_kits();
        let id = t.kits.for_family("steppe-yurt");
        assert_ne!(id, t.kits.default);
        let st = t.family(id);
        let felt = st.material(MATERIAL_MUD_BRICK);
        assert_eq!(
            (felt.wall, felt.roof),
            (Surface::Whitewash, Surface::Whitewash)
        );
        use timefly_core::settlement::layout::{FORM_HOUSE, FORM_SHELTER};
        for form in [FORM_HOUSE, FORM_SHELTER] {
            let m = crate::meshes::MESHES[usize::from(st.mesh(form, Climate::Cold))];
            assert_eq!(m, "yurt");
        }
        for cited in ["Anthony", "Andrews"] {
            assert!(st.references.iter().any(|r| r.contains(cited)), "{cited}");
        }
    }

    #[test]
    fn southeast_asia_builds_on_stilts() {
        let t = shipped_kits();
        let id = t.kits.for_family("asian-stilts");
        assert_ne!(id, t.kits.default);
        let sa = t.family(id);
        let village = sa.material(MATERIAL_MUD_BRICK);
        assert_eq!(
            (village.wall, village.roof),
            (Surface::Reed, Surface::Thatch)
        );
        use timefly_core::settlement::layout::{FORM_HOUSE, FORM_SHELTER};
        for form in [FORM_HOUSE, FORM_SHELTER] {
            let m = crate::meshes::MESHES[usize::from(sa.mesh(form, Climate::Warm))];
            assert_eq!(m, "stilt_house");
        }
        for cited in ["Higham", "Waterson"] {
            assert!(sa.references.iter().any(|r| r.contains(cited)), "{cited}");
        }
    }

    #[test]
    fn the_pacific_builds_pole_and_thatch_and_stilts() {
        let t = shipped_kits();
        let id = t.kits.for_family("pacific-islands");
        assert_ne!(id, t.kits.default);
        let pa = t.family(id);
        use timefly_core::settlement::layout::{FORM_HOUSE, FORM_SHELTER};
        let mesh = |form| crate::meshes::MESHES[usize::from(pa.mesh(form, Climate::Warm))];
        assert_eq!(mesh(FORM_HOUSE), "thatched_house");
        assert_eq!(mesh(FORM_SHELTER), "stilt_house");
        assert!(pa.references.iter().any(|r| r.contains("Kirch")));
    }

    #[test]
    fn the_arctic_builds_winter_houses_and_tents() {
        let t = shipped_kits();
        let id = t.kits.for_family("northern-arctic");
        assert_ne!(id, t.kits.default);
        let ar = t.family(id);
        use timefly_core::settlement::layout::{FORM_COURTYARD_HOUSE, FORM_HOUSE, FORM_SHELTER};
        let mesh = |form| crate::meshes::MESHES[usize::from(ar.mesh(form, Climate::Cold))];
        assert_eq!(mesh(FORM_HOUSE), "pit_house");
        assert_eq!(mesh(FORM_COURTYARD_HOUSE), "pit_house");
        assert_eq!(mesh(FORM_SHELTER), "hide_tent");
        let tent = ar.material(MATERIAL_REED);
        assert_eq!(tent.wall, Surface::Hide);
        // Sod and turf roofs draw as earth tinted green: as thatch they read as straw (the Mac's
        // Point Hope render, 2026-12-04).
        let winter = ar.material(MATERIAL_MUD_BRICK);
        assert_eq!(winter.roof, Surface::MudPlaster);
        let [r, g, b] = winter.roof_tint;
        assert!(g > r && g > b, "{:?}", winter.roof_tint);
        assert!(ar.references.iter().any(|r| r.contains("McGhee")));
    }

    #[test]
    fn the_chibchan_kit_draws_round_houses_terraces_and_spheres() {
        let t = shipped_kits();
        let id = t.kits.for_family("chibchan");
        assert_ne!(id, t.kits.default);
        let ch = t.family(id);
        use timefly_core::settlement::layout::{FORM_HOUSE, FORM_SHELTER, FORM_SPHERE};
        let mesh = |form| crate::meshes::MESHES[usize::from(ch.mesh(form, Climate::Warm))];
        assert_eq!(mesh(FORM_HOUSE), "round_house");
        assert_eq!(mesh(FORM_SHELTER), "round_house");
        assert_eq!(mesh(FORM_SPHERE), "sphere");
        // Terraces walled in stone with earth tops; the spheres smooth and grey.
        let terrace = ch.material(MATERIAL_BAKED_BRICK);
        assert_eq!(
            (terrace.wall, terrace.roof),
            (Surface::Stone, Surface::MudPlaster)
        );
        let sphere = ch.material(MATERIAL_MONUMENT);
        assert_eq!(sphere.id, MATERIAL_MONUMENT);
        assert_eq!(sphere.wall, Surface::Whitewash);
        assert!(sphere.wall_tint.iter().all(|&c| c < 0.7));
        for cited in ["Cooke", "Lothrop", "Reichel-Dolmatoff"] {
            assert!(ch.references.iter().any(|r| r.contains(cited)), "{cited}");
        }
        // A family without a monument material draws one as its baked brick.
        let indus = t.family(t.kits.for_family("indus"));
        let (brick, monument) = (
            indus.material(MATERIAL_BAKED_BRICK),
            indus.material(MATERIAL_MONUMENT),
        );
        assert_eq!(monument.id, MATERIAL_MONUMENT);
        assert_eq!((monument.wall, monument.roof), (brick.wall, brick.roof));
        assert!(
            t.families
                .iter()
                .all(|f| f.materials.len() <= MAX_KIT_MATERIALS)
        );
    }

    #[test]
    fn modern_towns_build_brick_and_render_under_tile() {
        let t = shipped_kits();
        let id = t.kits.for_family("modern");
        assert_ne!(id, t.kits.default);
        let mo = t.family(id);
        let brick = mo.material(MATERIAL_MUD_BRICK);
        assert_eq!(
            (brick.wall, brick.roof),
            (Surface::BakedBrick, Surface::RoofTile)
        );
        use timefly_core::settlement::layout::{FORM_COURTYARD_HOUSE, FORM_HOUSE};
        let mesh = |form| crate::meshes::MESHES[usize::from(mo.mesh(form, Climate::Temperate))];
        assert_eq!(mesh(FORM_HOUSE), "porch_house");
        assert_eq!(mesh(FORM_COURTYARD_HOUSE), "courtyard_house");
    }

    #[test]
    fn present_day_towns_build_glass_towers_flats_and_houses() {
        use timefly_core::settlement::layout::{
            FORM_COURTYARD_HOUSE, FORM_HOUSE, FORM_STEPPED, MATERIAL_MONUMENT,
        };
        let t = shipped_kits();
        let mo = t.family(t.kits.for_family("metro"));
        assert_eq!(mo.id, "metro");
        let mesh = |form| crate::meshes::MESHES[usize::from(mo.mesh(form, Climate::Temperate))];
        assert_eq!(mesh(FORM_STEPPED), "tower");
        assert_eq!(mesh(FORM_COURTYARD_HOUSE), "flats");
        assert_eq!(mesh(FORM_HOUSE), "porch_house");
        let concrete = mo.material(MATERIAL_MONUMENT);
        assert_eq!(
            (concrete.wall, concrete.roof),
            (Surface::Whitewash, Surface::Stone)
        );
    }

    /// A dense city's districts (Karachi, Mumbai, Dhaka) build walk-ups under flat roofs, painted
    /// pale with a window to each room, where the metro's thinner districts keep brick houses
    /// under dark roofs; its towers and flats are the metro's.
    #[test]
    fn dense_cities_build_pale_flat_roofed_walk_ups() {
        use timefly_core::settlement::city::fabric::DENSE_FAMILY;
        use timefly_core::settlement::layout::{FORM_COURTYARD_HOUSE, FORM_HOUSE, FORM_STEPPED};
        let t = shipped_kits();
        let dense = t.family(t.kits.for_family(DENSE_FAMILY));
        assert_eq!(dense.id, DENSE_FAMILY);
        let metro = t.family(t.kits.for_family("metro"));
        let mesh = |form| crate::meshes::MESHES[usize::from(dense.mesh(form, Climate::Warm))];
        assert_eq!(mesh(FORM_HOUSE), "house");
        assert_eq!(mesh(FORM_COURTYARD_HOUSE), "flats");
        assert_eq!(mesh(FORM_STEPPED), "tower");
        for m in [MATERIAL_BAKED_BRICK, MATERIAL_MUD_BRICK] {
            let paint = dense.material(m);
            assert_eq!(paint.wall, Surface::Whitewash);
            assert_eq!(paint.facade, Facade::Windows);
            assert_ne!(paint.roof, Surface::Stone);
        }
        for m in [MATERIAL_MONUMENT, MATERIAL_REED] {
            assert_eq!(dense.material(m), metro.material(m));
        }
    }

    /// Venice's surveyed houses are plastered red or ochre under hipped roofs of tile, with a
    /// window to each room, not brick office blocks (Tony's canal shot, 2026-12-23).
    #[test]
    fn venices_houses_are_plastered_under_tile() {
        use timefly_core::settlement::city::venice::FAMILY;
        use timefly_core::settlement::layout::FORM_HOUSE;
        let t = shipped_kits();
        let kit = t.family(t.kits.for_family(FAMILY));
        assert_eq!(kit.id, FAMILY);
        let mesh = crate::meshes::MESHES[usize::from(kit.mesh(FORM_HOUSE, Climate::Warm))];
        assert_eq!(mesh, "hipped_house");
        for m in [MATERIAL_BAKED_BRICK, MATERIAL_MUD_BRICK] {
            let paint = kit.material(m);
            assert_eq!(
                (paint.wall, paint.roof, paint.facade),
                (Surface::Whitewash, Surface::RoofTile, Facade::Windows)
            );
        }
    }

    /// The present-day kits face an early tower in pale dressed stone, a window to each room;
    /// a kit that names none draws it as its baked brick (Tony, 2026-12-17).
    #[test]
    fn present_day_kits_face_early_towers_in_pale_stone() {
        use timefly_core::settlement::layout::MATERIAL_STONE;
        let t = shipped_kits();
        for id in ["metro", "metro-dense"] {
            let kit = t.family(t.kits.for_family(id));
            let stone = kit.material(MATERIAL_STONE);
            assert_eq!(stone.id, MATERIAL_STONE, "{id}");
            assert_eq!(
                (stone.wall, stone.facade),
                (Surface::Stone, Facade::Windows),
                "{id}"
            );
            // Pale: brighter than the stone surface's own grey, warm rather than blue.
            assert!(stone.wall_tint.iter().all(|&c| c > 1.2), "{id}");
            assert!(stone.wall_tint[0] >= stone.wall_tint[2], "{id}");
        }
        let modern = t.family(t.kits.for_family("modern"));
        let (brick, stone) = (
            modern.material(MATERIAL_BAKED_BRICK),
            modern.material(MATERIAL_STONE),
        );
        assert_eq!(stone.id, MATERIAL_STONE);
        assert_eq!((stone.wall, stone.wall_tint), (brick.wall, brick.wall_tint));
        assert!(
            t.families
                .iter()
                .all(|f| f.materials.len() == MAX_KIT_MATERIALS)
        );
    }

    /// The town-house kits name no modern facade: the shader hangs sash windows on a mapped
    /// block's walls where its kit has none (`settlement.wesl`).
    #[test]
    fn the_town_house_kits_leave_their_walls_to_sashes() {
        use timefly_core::settlement::europe::town_family;
        let t = shipped_kits();
        let kits: Vec<_> = t.families.iter().filter(|f| town_family(&f.id)).collect();
        assert_eq!(kits.len(), 3);
        let mut walls = kits.iter().flat_map(|f| &f.materials);
        assert!(walls.all(|m| m.facade == Facade::Plain));
    }

    /// Far off, the present-day towers show their glass and the lower blocks their brick and
    /// windows (owner, 2026-12-09: the towers "look like cardboard"); other kits' boxes are
    /// plain.
    #[test]
    fn the_present_day_kit_names_its_facades() {
        let t = shipped_kits();
        let metro = t.family(t.kits.for_family("metro"));
        assert_eq!(metro.material(MATERIAL_MONUMENT).facade, Facade::Glazed);
        assert_eq!(metro.material(MATERIAL_BAKED_BRICK).facade, Facade::Windows);
        assert_eq!(metro.material(MATERIAL_MUD_BRICK).facade, Facade::Windows);
        assert_eq!(metro.material(MATERIAL_REED).facade, Facade::House);
        let indus = t.family(t.kits.for_family("indus"));
        assert!(indus.materials.iter().all(|m| m.facade == Facade::Plain));
        let bad = include_str!("../../../data/culture/kits.json").replacen(
            "\"facade\": \"glazed\"",
            "\"facade\": \"mirrored\"",
            1,
        );
        assert!(kits_from_json(&bad).is_err());
    }

    /// The Native families of 1500 CE on (the contact table): bark longhouses and wigwams in
    /// the eastern woods, earth lodges and tipis on the Plains; the Lenape's and Haudenosaunee's
    /// documented villages and Cahokia build with them.
    #[test]
    fn the_native_kits_draw_longhouses_wigwams_earth_lodges_and_tipis() {
        use timefly_core::settlement::layout::{FORM_HOUSE, FORM_SHELTER};
        let t = shipped_kits();
        let mesh = |family: &str, form, climate| {
            let f = t.family(t.kits.for_family(family));
            crate::meshes::MESHES[usize::from(f.mesh(form, climate))]
        };
        for c in Climate::ALL {
            assert_eq!(mesh("eastern-woodlands", FORM_SHELTER, c), "bark_longhouse");
            assert_eq!(mesh("eastern-woodlands", FORM_HOUSE, c), "brush_hut");
            assert_eq!(mesh("plains", FORM_HOUSE, c), "earth_lodge");
            assert_eq!(mesh("plains", FORM_SHELTER, c), "hide_tent");
        }
        assert_eq!(
            t.kits.for_culture(Some("Lenape")),
            t.kits.for_family("eastern-woodlands")
        );
        assert_eq!(
            t.kits.for_culture(Some("Haudenosaunee")),
            t.kits.for_family("eastern-woodlands")
        );
        assert_eq!(
            t.kits.for_culture(Some("Mississippian")),
            t.kits.for_family("north-american")
        );
    }

    /// South Asia from 1858 (the owner's Sindh bug shot of 1929): kutcha mud, brick under a
    /// tiled gable, limewashed brick, and limewash under corrugated iron (the tile greyed).
    #[test]
    fn south_asia_builds_brick_tile_and_iron_from_1858() {
        use timefly_core::settlement::layout::{FORM_HOUSE, FORM_SHELTER};
        let t = shipped_kits();
        let id = t
            .kits
            .for_family(timefly_core::settlement::south_asia::FAMILY);
        assert_ne!(id, t.kits.default);
        let sa = t.family(id);
        let surfaces = |m| {
            let m = sa.material(m);
            (m.wall, m.roof)
        };
        assert_eq!(
            surfaces(MATERIAL_MUD_BRICK),
            (Surface::MudPlaster, Surface::MudPlaster)
        );
        assert_eq!(
            surfaces(MATERIAL_BAKED_BRICK),
            (Surface::BakedBrick, Surface::RoofTile)
        );
        assert_eq!(
            surfaces(MATERIAL_MONUMENT),
            (Surface::Whitewash, Surface::Whitewash)
        );
        let iron = sa.material(MATERIAL_REED);
        assert_eq!(
            (iron.wall, iron.roof),
            (Surface::Whitewash, Surface::RoofTile)
        );
        // The iron reads grey, not the tile's terracotta: the tint multiplies the palette in
        // linear light, as the shader does (a tint checked on the sRGB bytes drew it brown).
        let grey = crate::textures::mean_linear(Surface::RoofTile, iron.roof_tint);
        let srgb = |c: f32| 255.0 * bevy_color::Color::linear_rgb(c, c, c).to_srgba().red;
        let rgb = [srgb(grey.x), srgb(grey.y), srgb(grey.z)];
        assert!(rgb.iter().all(|&c| (c - rgb[0]).abs() < 12.0), "{rgb:?}");
        assert!((80.0..140.0).contains(&rgb[1]), "{rgb:?}");
        for c in Climate::ALL {
            let mesh = |form| crate::meshes::MESHES[usize::from(sa.mesh(form, c))];
            assert_eq!(mesh(FORM_SHELTER), "gabled_house");
            assert_eq!(mesh(FORM_HOUSE), "house");
        }
        assert_eq!(sa.era_bce, (-1858.0, -2025.0));
        // Where the rains thatch the kutcha house, the same family with mud under thatch.
        let wet = t.family(
            t.kits
                .for_family(timefly_core::settlement::south_asia::WET_FAMILY),
        );
        assert_ne!(wet.id, sa.id);
        let kutcha = wet.material(MATERIAL_MUD_BRICK);
        assert_eq!(
            (kutcha.wall, kutcha.roof),
            (Surface::MudPlaster, Surface::Thatch)
        );
        for m in [MATERIAL_BAKED_BRICK, MATERIAL_REED, MATERIAL_MONUMENT] {
            assert_eq!(wet.material(m), sa.material(m));
        }
        for c in Climate::ALL {
            assert_eq!(wet.mesh(FORM_SHELTER, c), sa.mesh(FORM_SHELTER, c));
        }
    }

    /// South Asia from 1000 BCE to 1858: mud under a flat roof, mud under country tile or thatch
    /// on a low-walled steep gable, and lime-plastered brick.
    #[test]
    fn south_asia_builds_mud_thatch_and_country_tile_before_the_raj() {
        use timefly_core::settlement::layout::{FORM_HOUSE, FORM_SHELTER};
        let t = shipped_kits();
        let id = t
            .kits
            .for_family(timefly_core::settlement::south_asia::VILLAGE_FAMILY);
        assert_ne!(id, t.kits.default);
        let sv = t.family(id);
        let surfaces = |m| {
            let m = sv.material(m);
            (m.wall, m.roof)
        };
        assert_eq!(
            surfaces(MATERIAL_MUD_BRICK),
            (Surface::MudPlaster, Surface::MudPlaster)
        );
        assert_eq!(
            surfaces(MATERIAL_BAKED_BRICK),
            (Surface::MudPlaster, Surface::RoofTile)
        );
        assert_eq!(
            surfaces(MATERIAL_REED),
            (Surface::MudPlaster, Surface::Thatch)
        );
        assert_eq!(
            surfaces(MATERIAL_MONUMENT),
            (Surface::Whitewash, Surface::Whitewash)
        );
        for c in Climate::ALL {
            let mesh = |form| crate::meshes::MESHES[usize::from(sv.mesh(form, c))];
            assert_eq!(mesh(FORM_SHELTER), "thatched_house");
            assert_eq!(mesh(FORM_HOUSE), "house");
        }
        assert_eq!(sv.era_bce, (1000.0, -1858.0));
    }

    /// Madagascar (the owner's Ambositra shot, 2026-12-16): no family draws a courtyard block;
    /// the highlands' houses are earth or timber under thatch before 1869 and the brick veranda
    /// house after, under tile or iron (the tile greyed); the east coast's on piles.
    #[test]
    fn madagascar_builds_its_own_houses() {
        use timefly_core::settlement::layout::{FORM_COURTYARD_HOUSE, FORM_HOUSE, FORM_SHELTER};
        use timefly_core::settlement::madagascar::{
            BRICK_FAMILY, EAST_FAMILY, HIGHLAND_FAMILY, WEST_FAMILY,
        };
        let t = shipped_kits();
        let family = |id| t.family(t.kits.for_family(id));
        for id in [HIGHLAND_FAMILY, BRICK_FAMILY, EAST_FAMILY, WEST_FAMILY] {
            let f = family(id);
            assert_eq!(f.id, id);
            for c in Climate::ALL {
                let mesh = crate::meshes::MESHES[usize::from(f.mesh(FORM_COURTYARD_HOUSE, c))];
                assert_ne!(mesh, "courtyard_house", "{id}");
            }
        }
        let mesh =
            |id, form| crate::meshes::MESHES[usize::from(family(id).mesh(form, Climate::Warm))];
        assert_eq!(mesh(HIGHLAND_FAMILY, FORM_HOUSE), "thatched_house");
        assert_eq!(mesh(BRICK_FAMILY, FORM_HOUSE), "veranda_house");
        assert_eq!(mesh(BRICK_FAMILY, FORM_COURTYARD_HOUSE), "house");
        assert_eq!(mesh(EAST_FAMILY, FORM_HOUSE), "stilt_house");
        assert_eq!(mesh(WEST_FAMILY, FORM_SHELTER), "stilt_house");
        let surfaces = |id, m| {
            let m = family(id).material(m);
            (m.wall, m.roof)
        };
        assert_eq!(
            surfaces(HIGHLAND_FAMILY, MATERIAL_MUD_BRICK),
            (Surface::MudPlaster, Surface::Thatch)
        );
        assert_eq!(
            surfaces(BRICK_FAMILY, MATERIAL_BAKED_BRICK),
            (Surface::BakedBrick, Surface::RoofTile)
        );
        assert_eq!(
            surfaces(EAST_FAMILY, MATERIAL_MUD_BRICK),
            (Surface::Reed, Surface::Thatch)
        );
        for id in [BRICK_FAMILY, EAST_FAMILY, WEST_FAMILY] {
            assert_eq!(
                surfaces(id, MATERIAL_MONUMENT),
                (Surface::Whitewash, Surface::Whitewash)
            );
            // The iron reads grey, as South Asia's does.
            let iron = family(id).material(MATERIAL_REED);
            assert_eq!(iron.roof, Surface::RoofTile);
            let grey = crate::textures::mean_linear(Surface::RoofTile, iron.roof_tint);
            let srgb = |c: f32| 255.0 * bevy_color::Color::linear_rgb(c, c, c).to_srgba().red;
            let rgb = [srgb(grey.x), srgb(grey.y), srgb(grey.z)];
            assert!(
                rgb.iter().all(|&c| (c - rgb[0]).abs() < 12.0),
                "{id} {rgb:?}"
            );
        }
    }

    /// Southeast Asia's families draw no courtyard blocks: houses on piles or the ground,
    /// shophouses of plastered brick under tile, iron that reads grey.
    #[test]
    fn southeast_asia_builds_its_own_houses() {
        use timefly_core::settlement::layout::{FORM_COURTYARD_HOUSE, FORM_HOUSE, FORM_SHELTER};
        use timefly_core::settlement::southeast_asia::{
            GROUND_FAMILY, GROUND_TOWN_FAMILY, TOWN_FAMILY,
        };
        let t = shipped_kits();
        let family = |id| t.family(t.kits.for_family(id));
        let mesh =
            |id, form| crate::meshes::MESHES[usize::from(family(id).mesh(form, Climate::Warm))];
        for id in [GROUND_FAMILY, TOWN_FAMILY, GROUND_TOWN_FAMILY] {
            assert_eq!(family(id).id, id);
            assert_ne!(mesh(id, FORM_COURTYARD_HOUSE), "courtyard_house", "{id}");
        }
        assert_eq!(mesh(GROUND_FAMILY, FORM_HOUSE), "thatched_house");
        assert_eq!(mesh(TOWN_FAMILY, FORM_HOUSE), "stilt_house");
        assert_eq!(mesh(GROUND_TOWN_FAMILY, FORM_HOUSE), "thatched_house");
        for id in [TOWN_FAMILY, GROUND_TOWN_FAMILY] {
            assert_eq!(mesh(id, FORM_SHELTER), "gabled_house");
            let shop = family(id).material(MATERIAL_BAKED_BRICK);
            assert_eq!(
                (shop.wall, shop.roof),
                (Surface::Whitewash, Surface::RoofTile)
            );
            let iron = family(id).material(MATERIAL_REED);
            assert_eq!(iron.roof, Surface::RoofTile);
            let grey = crate::textures::mean_linear(Surface::RoofTile, iron.roof_tint);
            let srgb = |c: f32| 255.0 * bevy_color::Color::linear_rgb(c, c, c).to_srgba().red;
            let rgb = [srgb(grey.x), srgb(grey.y), srgb(grey.z)];
            assert!(
                rgb.iter().all(|&c| (c - rgb[0]).abs() < 12.0),
                "{id} {rgb:?}"
            );
        }
    }

    /// Africa's families draw no courtyard blocks: round houses (rectangular in the forest),
    /// square houses under iron that reads grey, the Ethiopian better tukul of stone.
    #[test]
    fn africa_builds_its_own_houses() {
        use timefly_core::settlement::africa::{ETHIOPIAN_FAMILY, FOREST_FAMILY, ROUND_FAMILY};
        use timefly_core::settlement::layout::{FORM_COURTYARD_HOUSE, FORM_HOUSE, FORM_SHELTER};
        let t = shipped_kits();
        let family = |id| t.family(t.kits.for_family(id));
        let mesh =
            |id, form| crate::meshes::MESHES[usize::from(family(id).mesh(form, Climate::Warm))];
        for id in [ROUND_FAMILY, ETHIOPIAN_FAMILY, FOREST_FAMILY] {
            assert_eq!(family(id).id, id);
            assert_eq!(mesh(id, FORM_COURTYARD_HOUSE), "house", "{id}");
            assert_eq!(mesh(id, FORM_SHELTER), "gabled_house", "{id}");
            let iron = family(id).material(MATERIAL_REED);
            assert_eq!(iron.roof, Surface::RoofTile);
            let grey = crate::textures::mean_linear(Surface::RoofTile, iron.roof_tint);
            let srgb = |c: f32| 255.0 * bevy_color::Color::linear_rgb(c, c, c).to_srgba().red;
            let rgb = [srgb(grey.x), srgb(grey.y), srgb(grey.z)];
            assert!(
                rgb.iter().all(|&c| (c - rgb[0]).abs() < 12.0),
                "{id} {rgb:?}"
            );
        }
        assert_eq!(mesh(ROUND_FAMILY, FORM_HOUSE), "round_house");
        assert_eq!(mesh(ETHIOPIAN_FAMILY, FORM_HOUSE), "round_house");
        assert_eq!(mesh(FOREST_FAMILY, FORM_HOUSE), "gabled_house");
        assert_eq!(
            family(ETHIOPIAN_FAMILY).material(MATERIAL_BAKED_BRICK).wall,
            Surface::Stone
        );
    }

    /// The steppe's and Russia's families: gabled log or whitewashed houses, iron that reads
    /// grey, no courtyard blocks.
    #[test]
    fn russia_builds_log_and_whitewashed_houses() {
        use timefly_core::settlement::layout::{FORM_COURTYARD_HOUSE, FORM_SHELTER};
        use timefly_core::settlement::steppe::{IZBA_FAMILY, KHATA_FAMILY};
        let t = shipped_kits();
        let family = |id| t.family(t.kits.for_family(id));
        let mesh =
            |id, form| crate::meshes::MESHES[usize::from(family(id).mesh(form, Climate::Cold))];
        for id in [IZBA_FAMILY, KHATA_FAMILY] {
            assert_eq!(family(id).id, id);
            assert_eq!(mesh(id, FORM_SHELTER), "gabled_house", "{id}");
            assert_eq!(mesh(id, FORM_COURTYARD_HOUSE), "house", "{id}");
            let iron = family(id).material(MATERIAL_BAKED_BRICK);
            assert_eq!(iron.roof, Surface::RoofTile);
            let grey = crate::textures::mean_linear(Surface::RoofTile, iron.roof_tint);
            let srgb = |c: f32| 255.0 * bevy_color::Color::linear_rgb(c, c, c).to_srgba().red;
            let rgb = [srgb(grey.x), srgb(grey.y), srgb(grey.z)];
            assert!(
                rgb.iter().all(|&c| (c - rgb[0]).abs() < 12.0),
                "{id} {rgb:?}"
            );
        }
        assert_eq!(
            family(IZBA_FAMILY).material(MATERIAL_REED).wall,
            Surface::Timber
        );
        assert_eq!(
            family(KHATA_FAMILY).material(MATERIAL_REED).wall,
            Surface::Whitewash
        );
    }

    /// The Caribbean's family: timber under shingles, thatched cottages, grey iron, concrete.
    #[test]
    fn the_caribbean_builds_timber_thatch_and_iron() {
        use timefly_core::settlement::caribbean::TIMBER_FAMILY;
        use timefly_core::settlement::layout::{FORM_COURTYARD_HOUSE, FORM_SHELTER};
        let t = shipped_kits();
        let family = t.family(t.kits.for_family(TIMBER_FAMILY));
        assert_eq!(family.id, TIMBER_FAMILY);
        let mesh = |form| crate::meshes::MESHES[usize::from(family.mesh(form, Climate::Warm))];
        assert_eq!(mesh(FORM_SHELTER), "gabled_house");
        assert_eq!(mesh(FORM_COURTYARD_HOUSE), "house");
        let iron = family.material(MATERIAL_BAKED_BRICK);
        assert_eq!(iron.roof, Surface::RoofTile);
        let grey = crate::textures::mean_linear(Surface::RoofTile, iron.roof_tint);
        let srgb = |c: f32| 255.0 * bevy_color::Color::linear_rgb(c, c, c).to_srgba().red;
        let rgb = [srgb(grey.x), srgb(grey.y), srgb(grey.z)];
        assert!(rgb.iter().all(|&c| (c - rgb[0]).abs() < 12.0), "{rgb:?}");
        assert_eq!(family.material(MATERIAL_REED).roof, Surface::Thatch);
        assert_eq!(family.material(MATERIAL_MUD_BRICK).wall, Surface::Timber);
    }

    /// The Pacific's village family (thatch, iron, a church) and its colonial towns' veranda
    /// houses under grey iron.
    #[test]
    fn the_pacific_builds_fale_and_veranda_houses() {
        use timefly_core::settlement::layout::{FORM_HOUSE, FORM_SHELTER};
        use timefly_core::settlement::pacific::{COLONIAL_FAMILY, VILLAGE_FAMILY};
        let t = shipped_kits();
        let family = |id| t.family(t.kits.for_family(id));
        let mesh =
            |id, form| crate::meshes::MESHES[usize::from(family(id).mesh(form, Climate::Warm))];
        assert_eq!(family(VILLAGE_FAMILY).id, VILLAGE_FAMILY);
        assert_eq!(family(COLONIAL_FAMILY).id, COLONIAL_FAMILY);
        assert_eq!(mesh(VILLAGE_FAMILY, FORM_HOUSE), "thatched_house");
        assert_eq!(mesh(VILLAGE_FAMILY, FORM_SHELTER), "stilt_house");
        assert_eq!(mesh(COLONIAL_FAMILY, FORM_SHELTER), "veranda_house");
        let grey = |m: &KitMaterial| {
            let c = crate::textures::mean_linear(Surface::RoofTile, m.roof_tint);
            let srgb = |c: f32| 255.0 * bevy_color::Color::linear_rgb(c, c, c).to_srgba().red;
            let rgb = [srgb(c.x), srgb(c.y), srgb(c.z)];
            m.roof == Surface::RoofTile && rgb.iter().all(|&c| (c - rgb[0]).abs() < 12.0)
        };
        assert!(grey(family(VILLAGE_FAMILY).material(MATERIAL_BAKED_BRICK)));
        assert!(grey(family(VILLAGE_FAMILY).material(MATERIAL_MONUMENT)));
        assert!(grey(family(COLONIAL_FAMILY).material(MATERIAL_MUD_BRICK)));
        assert_eq!(
            family(VILLAGE_FAMILY).material(MATERIAL_MUD_BRICK).roof,
            Surface::Thatch
        );
    }

    /// Japan's family: minka under thatch, machiya under grey tile or boards.
    #[test]
    fn japan_builds_machiya_and_minka() {
        use timefly_core::settlement::japan::FAMILY;
        use timefly_core::settlement::layout::{FORM_COURTYARD_HOUSE, FORM_HOUSE, FORM_SHELTER};
        let t = shipped_kits();
        let family = t.family(t.kits.for_family(FAMILY));
        assert_eq!(family.id, FAMILY);
        let mesh = |form| crate::meshes::MESHES[usize::from(family.mesh(form, Climate::Temperate))];
        assert_eq!(mesh(FORM_HOUSE), "thatched_house");
        assert_eq!(mesh(FORM_SHELTER), "gabled_house");
        assert_ne!(mesh(FORM_COURTYARD_HOUSE), "courtyard_house");
        assert_eq!(family.material(MATERIAL_MUD_BRICK).roof, Surface::Thatch);
        assert_eq!(family.material(MATERIAL_REED).roof, Surface::Timber);
        let tile = family.material(MATERIAL_BAKED_BRICK);
        assert_eq!(tile.roof, Surface::RoofTile);
        let grey = crate::textures::mean_linear(Surface::RoofTile, tile.roof_tint);
        let srgb = |c: f32| 255.0 * bevy_color::Color::linear_rgb(c, c, c).to_srgba().red;
        let rgb = [srgb(grey.x), srgb(grey.y), srgb(grey.z)];
        assert!(rgb.iter().all(|&c| (c - rgb[0]).abs() < 12.0), "{rgb:?}");
    }

    /// Every family the coverage table names is built (Task 17 complete).
    #[test]
    fn every_coverage_family_is_built() {
        use timefly_core::settlement::coverage::KIT_FAMILIES;
        let t = shipped_kits();
        for (id, _) in KIT_FAMILIES {
            assert!(
                t.families.iter().any(|f| f.id == *id),
                "{id} is not in kits.json"
            );
        }
    }

    #[test]
    fn every_shipped_family_is_one_the_coverage_table_names() {
        use timefly_core::settlement::coverage::KIT_FAMILIES;
        for f in &shipped_kits().families {
            assert!(
                KIT_FAMILIES.iter().any(|(id, _)| *id == f.id),
                "{} is not in KIT_FAMILIES",
                f.id
            );
        }
    }

    #[test]
    fn bad_tables_are_refused() {
        let good = include_str!("../../../data/culture/kits.json");
        assert!(kits_from_json(good).is_ok());
        for (from, to) in [
            ("\"default\": \"indus\"", "\"default\": \"nowhere\""),
            ("\"wall\": \"reed\"", "\"wall\": \"glass\""),
            ("[2600, 1900]", "[1900, 2600]"),
            (
                "\"wall_tint\": [1.0, 1.0, 1.0]",
                "\"wall_tint\": [1.0, 1.0]",
            ),
            ("\"cold\": \"hide_tent\"", "\"cold\": \"igloo_tower\""),
            ("\"shelter\": {\"cold\"", "\"belfry\": {\"cold\""),
        ] {
            let bad = good.replacen(from, to, 1);
            assert_ne!(bad, good, "{from}");
            assert!(kits_from_json(&bad).is_err(), "{to}");
        }
    }
}
