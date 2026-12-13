//! Backpropagation through two tanh units and a linear readout.
type Params=[f64;7];

fn forward(p:&Params,x:f64)->(f64,f64,f64) {
    let (u,v)=((p[0]*x+p[1]).tanh(),(p[2]*x+p[3]).tanh());
    (u,v,p[4]*u+p[5]*v+p[6])
}

fn loss(p:&Params,x:f64,y:f64)->f64 {
    0.5*(forward(p,x).2-y).powi(2)
}

fn grad(p:&Params,x:f64,y:f64)->Params {
    let (u,v,pred)=forward(p,x);
    let e=pred-y;
    let (du,dv)=(e*p[4]*(1.0-u*u),e*p[5]*(1.0-v*v));
    [du*x,du,dv*x,dv,e*u,e*v,e]
}

fn check()->usize {
    let mut n=0;
    let step=1e-5;
    for seed in 0..48 {
        let p=std::array::from_fn(|j| (((seed+1)*(j+3)+j*j)%31) as f64/20.0-0.75);
        for (x,y) in [(-1.0,0.2),(-0.5,-0.2),(0.0,0.0),(0.5,0.4),(1.0,0.8)] {
            for (k,g) in grad(&p,x,y).into_iter().enumerate() {
                let (mut a,mut b)=(p,p);
                a[k]+=step;b[k]-=step;
                let oracle=(loss(&a,x,y)-loss(&b,x,y))/(2.0*step);
                assert!((oracle-g).abs()<1e-8);
                n+=1;
            }
        }
    }
    n
}

fn demo()->(f64,f64) {
    let p=[0.4,-0.3,-0.2,0.1,0.4,-0.2,-0.1];
    let (x,y)=(0.6,0.8);
    let g=grad(&p,x,y);
    let q=std::array::from_fn(|i|p[i]-0.1*g[i]);
    let (a,b)=(loss(&p,x,y),loss(&q,x,y));
    assert!(b<a);
    (a,b)
}

fn main() {
    println!("finite-difference comparisons: {}",check());
    let (a,b)=demo();
    println!("one training example: loss {a:.6} -> {b:.6}");
}

#[test]
fn numerical_gradient_and_descent() { assert_eq!(check(),1680); demo(); }
