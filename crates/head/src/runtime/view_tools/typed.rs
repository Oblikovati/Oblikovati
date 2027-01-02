// SPDX-License-Identifier: GPL-2.0-only
//! The numbers that the user types for a tool of the view, such as "30 20" or "r 15" (#4405).

/// Absolute numbers, or numbers from the present state after the letter "r".
#[derive(Clone, Debug, PartialEq)]
pub(in crate::runtime) struct TypedNumbers {
    pub(super) numbers: Vec<f64>,
    pub(super) is_relative: bool,
}

impl TypedNumbers {
    /// `None` for a line that has another word, because it is a command.
    pub(in crate::runtime) fn read(line: &str) -> Option<Self> {
        let line = line.trim();
        let rest = line.strip_prefix(['r', 'R']);
        let words = rest.unwrap_or(line).split([' ', ',']);
        let words = words.filter(|word| !word.is_empty());
        let numbers: Option<Vec<f64>> = words.map(number).collect();
        let numbers = numbers.filter(|numbers| !numbers.is_empty())?;
        Some(Self {
            numbers,
            is_relative: rest.is_some(),
        })
    }

    /// The factors for X, Y and Z. One that is not typed is 1, and a factor is always from the
    /// present size.
    pub(in crate::runtime) fn factors(&self) -> Result<[String; 3], String> {
        let typed = &self.numbers;
        if typed.len() > 3 || typed.contains(&0.0) {
            return Err(format!("{typed:?}: expected 1 to 3 numbers that are not 0"));
        }
        let factor = |index: usize| typed.get(index).map_or("1".into(), f64::to_string);
        Ok(std::array::from_fn(factor))
    }

    /// True for numbers from the present state.
    pub(in crate::runtime) fn is_relative(&self) -> bool {
        self.is_relative
    }

    pub(in crate::runtime) fn numbers(&self) -> &[f64] {
        &self.numbers
    }

    /// One factor for X, Y and Z, from the present size.
    pub(in crate::runtime) fn uniform_factor(&self) -> Result<[String; 3], String> {
        match self.numbers.as_slice() {
            [factor] if *factor != 0.0 => Ok([(); 3].map(|()| factor.to_string())),
            typed => Err(format!("{typed:?}: expected 1 number that is not 0")),
        }
    }

    /// The numbers from `present` for a relative entry. A number that is not typed keeps the
    /// present one.
    pub(super) fn over<const N: usize>(&self, present: [f64; N]) -> Result<[f64; N], String> {
        let typed = &self.numbers;
        if typed.len() > N {
            return Err(format!("{typed:?}: expected not more than {N} numbers"));
        }
        Ok(std::array::from_fn(|index| match typed.get(index) {
            Some(typed) if self.is_relative => present[index] + typed,
            Some(typed) => *typed,
            None => present[index],
        }))
    }
}

fn number(word: &str) -> Option<f64> {
    word.parse().ok().filter(|value: &f64| value.is_finite())
}

#[cfg(test)]
#[path = "typed_tests.rs"]
mod tests;
