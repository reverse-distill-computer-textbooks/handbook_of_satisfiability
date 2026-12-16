//! Deterministic DPLL for small Boolean CNFs.
fn var(l: i32) -> usize { l.unsigned_abs() as usize }
fn sign(l: i32) -> i8 { if l > 0 { 1 } else { -1 } }

fn search(clauses: &[Vec<i32>], mut values: Vec<i8>) -> Option<Vec<bool>> {
    let branch = loop {
        let mut unit = None;
        let mut branch = None;
        for clause in clauses {
            if clause.iter().any(|&l| values[var(l)] == sign(l)) { continue; }
            let mut missing = clause.iter().copied().filter(|&l| values[var(l)] == 0);
            let first = missing.next()?;
            if missing.next().is_none() {
                unit = Some(first);
                break;
            }
            branch.get_or_insert(var(first));
        }
        if let Some(l) = unit { values[var(l)] = sign(l); }
        else { break branch; }
    };
    let Some(index) = branch else {
        return Some(values[1..].iter().map(|&v| v == 1).collect());
    };
    for v in [-1, 1] {
        values[index] = v;
        if let Some(answer) = search(clauses, values.clone()) { return Some(answer); }
    }
    None
}

fn witness(clauses: &[Vec<i32>], values: &[bool]) -> bool {
    clauses.iter().all(|c| c.iter().any(|&l| values[var(l)-1] == (l > 0)))
}

fn test() {
    let pool: Vec<Vec<i32>> = [0, 1, -1].into_iter().flat_map(|a|
        [0, 2, -2].into_iter().map(move |b| [a,b].into_iter().filter(|&v| v != 0).collect())
    ).collect();
    for mask in 0..512 {
        let clauses: Vec<_> = pool.iter().enumerate()
            .filter(|(i,_)| mask & (1 << i) != 0).map(|(_,c)| c.clone()).collect();
        let answer = search(&clauses, vec![0;3]);
        let possible = (0..4).any(|v| witness(&clauses, &[v & 1 != 0, v & 2 != 0]));
        assert_eq!(possible, answer.is_some());
        if let Some(v) = answer { assert!(witness(&clauses, &v)); }
    }
    println!("512 CNFs checked against truth tables");
}

fn main() {
    if std::env::args().skip(1).eq(["--test"]) {
        test();
    } else {
        let clauses = vec![vec![-1,-2,3], vec![1,-3], vec![2,-3], vec![1], vec![-3]];
        let v = search(&clauses, vec![0;4]).expect("model");
        assert!(witness(&clauses, &v));
        println!("a b z: {} {} {}", u8::from(v[0]), u8::from(v[1]), u8::from(v[2]));
    }
}
