//! Full-window root alpha-beta in a toy depth-three binary game tree.
const PAYOFFS: [i8; 3] = [-1, 0, 1];

fn minimax_bottom_up(l: &[i8; 8]) -> i8 {
    let [a,b,c,d,e,f,g,h] = *l;
    a.max(b).min(c.max(d)).max(e.max(f).min(g.max(h)))
}

fn search(l: &[i8], maximizing: bool, mut alpha: i8, mut beta: i8, visits: &mut usize) -> i8 {
    if l.len() == 1 {
        *visits += 1;
        return l[0];
    }
    let (left,right) = l.split_at(l.len()/2);
    let mut value = if maximizing { -2 } else { 2 };
    for child in [left,right] {
        let v = search(child,!maximizing,alpha,beta,visits);
        if maximizing {
            value = value.max(v);
            alpha = alpha.max(value);
        } else {
            value = value.min(v);
            beta = beta.min(value);
        }
        if alpha >= beta { break; }
    }
    value
}

fn alpha_beta(l: &[i8;8]) -> (i8, usize) {
    assert!(l.iter().all(|v| PAYOFFS.contains(v)));
    let mut visits = 0;
    (search(l,true,-2,2,&mut visits),visits)
}

fn check() -> usize {
    let count = 3_usize.pow(8);
    for mut n in 0..count {
        let mut leaves = [0;8];
        for x in &mut leaves {
            *x = PAYOFFS[n % 3];
            n /= 3;
        }
        let score = minimax_bottom_up(&leaves);
        for _ in 0..2 {
            assert_eq!(minimax_bottom_up(&leaves), score);
            let (got,visits) = alpha_beta(&leaves);
            assert_eq!(got,score);
            assert!((1..=8).contains(&visits));
            leaves.reverse();
        }
    }
    count
}

fn demo() -> (i8,usize,usize) {
    let mut leaves = [-1,-1,0,-1,-1,-1,0,-1];
    let first = alpha_beta(&leaves);
    leaves.reverse();
    let second = alpha_beta(&leaves);
    assert_eq!((first,second),((-1,5),(-1,8)));
    (first.0,first.1,second.1)
}

fn main() {
    println!("leaf assignments: {}; two orders per assignment",check());
    let (value,x,y) = demo();
    println!("root value: {value}; leaf visits: {x} vs {y} (full minimax: 8)");
}

#[test]
fn exhaustive_and_demo() { assert_eq!(check(),6561); demo(); }
