use crate::prelude::*;


pub struct Capsule {
    pub mass: f32,
    pub inertia: Vec3,
    pub radius: f32,
    pub half: f32,
    pub turn: Mat3,
    pub at: Vec3,
    pub cg: Vec3,
    pub boxed: Option<Vec3>,
}

pub struct Link {
    pub name: String,
    pub capsules: Vec<Capsule>,
}

pub struct Joint {
    pub parent: usize,
    pub child: usize,
    pub in_parent: Mat3,
    pub at_parent: Vec3,
    pub in_child: Mat3,
    pub at_child: Vec3,
    pub half: Vec3,
}

pub struct Frag {
    pub links: Vec<Link>,
    pub joints: Vec<Joint>,
    pub pairs: Vec<(usize, usize)>,
}

impl Frag {
    pub fn to_text(&self) -> String {
        let f = |v: &[f32]| v.iter().map(|x| format!(" {x:?}")).collect::<String>();
        let mut s = String::new();
        for l in &self.links {
            s += &format!("link {} {}\n", l.name, l.capsules.len());
            for c in &l.capsules {
                let b = c.boxed.map_or(vec![0.0], |b| vec![1.0, b.x, b.y, b.z]);
                s += &format!("cap{}{}{}{}{}{}{}\n", f(&[c.mass]), f(&c.inertia.to_array()), f(&[c.radius, c.half]), f(&c.turn.to_cols_array()), f(&c.at.to_array()), f(&c.cg.to_array()), f(&b));
            }
        }
        for j in &self.joints {
            s += &format!("joint {} {}{}{}{}{}{}\n", j.parent, j.child, f(&j.in_parent.to_cols_array()), f(&j.at_parent.to_array()), f(&j.in_child.to_cols_array()), f(&j.at_child.to_array()), f(&j.half.to_array()));
        }
        for (a, b) in &self.pairs {
            s += &format!("pair {a} {b}\n");
        }
        s
    }

    pub fn from_text(text: &str) -> Result<Frag, String> {
        let mut fr = Frag { links: vec![], joints: vec![], pairs: vec![] };
        for line in text.lines() {
            let w: Vec<&str> = line.split_whitespace().collect();
            let n = |i: usize| w.get(i).and_then(|x| x.parse::<f32>().ok()).ok_or_else(|| format!("horse body: bad line {line:?}"));
            let v3 = |i: usize| Ok::<_, String>(Vec3::new(n(i)?, n(i + 1)?, n(i + 2)?));
            let m3 = |i: usize| Ok::<_, String>(Mat3::from_cols(v3(i)?, v3(i + 3)?, v3(i + 6)?));
            match w.first().copied() {
                Some("link") => fr.links.push(Link { name: w[1].into(), capsules: vec![] }),
                Some("cap") => {
                    let boxed = if n(22)? != 0.0 { Some(v3(23)?) } else { None };
                    let c = Capsule { mass: n(1)?, inertia: v3(2)?, radius: n(5)?, half: n(6)?, turn: m3(7)?, at: v3(16)?, cg: v3(19)?, boxed };
                    fr.links.last_mut().ok_or("horse body: a capsule before its link")?.capsules.push(c);
                }
                Some("joint") => fr.joints.push(Joint { parent: n(1)? as usize, child: n(2)? as usize, in_parent: m3(3)?, at_parent: v3(12)?, in_child: m3(15)?, at_child: v3(24)?, half: v3(27)? }),
                Some("pair") => fr.pairs.push((n(1)? as usize, n(2)? as usize)),
                _ => {}
            }
        }
        Ok(fr)
    }
}

pub const BUILT_IN_XML: &str = include_str!("horse_body/horse.xml");
pub const FARM_FRAG: &str = include_str!("horse_body/farm_frag.txt");
pub const ANIMALS: [(&str, &str); 7] = [("Horse", FARM_FRAG), ("Cow", include_str!("horse_body/farm_cow.txt")),
    ("Zebra", include_str!("horse_body/farm_zebra.txt")), ("Llama", include_str!("horse_body/farm_llama.txt")),
    ("Pig", include_str!("horse_body/farm_pig.txt")), ("Sheep", include_str!("horse_body/farm_sheep.txt")), ("Pug", include_str!("horse_body/farm_pug.txt"))];

impl Link {
    pub fn frame(&self) -> (Mat3, Vec3) {
        let m: f32 = self.capsules.iter().map(|c| c.mass).sum();
        let at = self.capsules.iter().map(|c| (c.at + c.turn * c.cg) * c.mass).sum::<Vec3>() / m.max(1e-6);
        (self.capsules[0].turn, at)
    }
}
