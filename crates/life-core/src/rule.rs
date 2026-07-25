#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Rule {
    birth: u16,
    survival: u16,
}

impl Rule {
    pub(crate) const fn conway() -> Self {
        Self {
            birth: 1 << 3,
            survival: (1 << 2) | (1 << 3),
        }
    }

    pub(crate) fn next_cell(self, current: u8, neighbors: u8) -> u8 {
        let conditions = if current == 0 {
            self.birth
        } else {
            self.survival
        };

        u8::from(conditions & (1 << neighbors) != 0)
    }
}

#[cfg(test)]
mod tests {
    use super::Rule;

    #[test]
    fn conway_rule_uses_b3_s23() {
        let rule = Rule::conway();

        for neighbors in 0..=8 {
            assert_eq!(rule.next_cell(0, neighbors), u8::from(neighbors == 3));
            assert_eq!(
                rule.next_cell(1, neighbors),
                u8::from(neighbors == 2 || neighbors == 3)
            );
        }
    }
}
