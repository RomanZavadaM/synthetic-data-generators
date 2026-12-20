//! Детерміновані генератори вигаданих даних.
//!
//! Один і той самий `seed` завжди дає той самий результат. Усі записи позначені
//! як синтетичні; телефони й пошта беруться зі штучних діапазонів.

/// Простий детермінований генератор псевдовипадкових чисел (SplitMix64).
#[derive(Debug, Clone)]
pub struct Rng(u64);

impl Rng {
    pub fn new(seed: u64) -> Self {
        Rng(seed)
    }

    pub fn next_u64(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }

    /// Число в діапазоні `0..n` (n > 0).
    pub fn below(&mut self, n: usize) -> usize {
        (self.next_u64() % n as u64) as usize
    }
}

const FIRST: &[&str] = &["Олена", "Андрій", "Марія", "Тарас", "Ірина", "Богдан", "Софія", "Левко"];
const LAST: &[&str] = &["Зразковенко", "Тестовий", "Прикладенко", "Вигаданюк", "Макетна", "Демченко"];

/// Вигадана особа. Не відповідає жодній справжній людині.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Person {
    pub first_name: String,
    pub last_name: String,
    pub email: String,
    pub phone: String,
    /// Завжди `true`: запис синтетичний.
    pub synthetic: bool,
}

/// Створює `count` вигаданих осіб за зерном `seed`.
pub fn persons(seed: u64, count: usize) -> Vec<Person> {
    let mut rng = Rng::new(seed);
    (0..count)
        .map(|i| {
            let first = FIRST[rng.below(FIRST.len())];
            let last = LAST[rng.below(LAST.len())];
            Person {
                first_name: first.to_string(),
                last_name: last.to_string(),
                email: format!("synthetic{}@example.com", i + 1),
                // Штучний діапазон: оператор «000» не існує.
                phone: format!("+38000{:07}", rng.below(10_000_000)),
                synthetic: true,
            }
        })
        .collect()
}

/// Подання набору як JSON-рядків (по одному запису на рядок).
pub fn to_jsonl(people: &[Person]) -> String {
    people
        .iter()
        .map(|p| {
            format!(
                "{{\"first_name\":\"{}\",\"last_name\":\"{}\",\"email\":\"{}\",\"phone\":\"{}\",\"synthetic\":true}}",
                p.first_name, p.last_name, p.email, p.phone
            )
        })
        .collect::<Vec<_>>()
        .join("\n")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn same_seed_same_result() {
        assert_eq!(persons(42, 20), persons(42, 20));
    }

    #[test]
    fn different_seed_differs() {
        assert_ne!(persons(1, 20), persons(2, 20));
    }

    #[test]
    fn records_are_marked_and_artificial() {
        for p in persons(7, 50) {
            assert!(p.synthetic);
            assert!(p.email.ends_with("@example.com"));
            assert!(p.phone.starts_with("+38000"));
        }
    }

    #[test]
    fn jsonl_has_one_line_per_record() {
        assert_eq!(to_jsonl(&persons(3, 5)).lines().count(), 5);
    }
}
