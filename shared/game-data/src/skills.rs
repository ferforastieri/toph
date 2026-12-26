//! Starter tuning for Solmar. Damage scales from the class editor's attributes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Effect {
    Strike,
    Guard,
    Heal,
    Inspire,
    Stagger,
    Siphon,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Skill {
    pub name: &'static str,
    pub effect: Effect,
    pub physical: bool,
    pub power: i64,
    pub cooldown: u64,
}

pub fn starter(class: &str) -> Option<Skill> {
    use Effect::*;
    let (name, effect, physical, power, cooldown) = match class {
        "warrior" => ("Ruptura", Strike, true, 155, 4),
        "guardian" => ("Bastião", Guard, false, 25, 9),
        "thief" => ("Drenagem", Siphon, true, 110, 4),
        "priest" => ("Alento", Heal, false, 150, 6),
        "wizard" => ("Selo arcano", Stagger, false, 110, 6),
        "archer" => ("Flecha precisa", Strike, true, 135, 3),
        "idoll" => ("Coro", Inspire, false, 20, 9),
        "magician" => ("Estilhaços", Strike, false, 145, 5),
        "soldier" => ("Disparo pesado", Strike, true, 175, 6),
        _ => return None,
    };
    Some(Skill {
        name,
        effect,
        physical,
        power,
        cooldown,
    })
}
#[cfg(test)]
mod tests {
    #[test]
    fn all_classes_have_distinct_skills() {
        let names = crate::CLASS_IDS.map(|id| super::starter(id).unwrap().name);
        assert_eq!(
            names
                .into_iter()
                .collect::<std::collections::HashSet<_>>()
                .len(),
            9
        );
        assert!(super::starter("unknown").is_none());
    }
}
