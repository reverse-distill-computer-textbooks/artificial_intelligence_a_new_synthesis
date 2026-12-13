"""Backpropagation through two tanh units and a linear readout."""
from math import tanh


def forward(p, x):
    u, v = tanh(p[0]*x+p[1]), tanh(p[2]*x+p[3])
    return u, v, p[4]*u + p[5]*v+p[6]


def loss(p, x, y):
    return 0.5 * (forward(p,x)[2]-y)**2


def grad(p, x, y):
    u,v,pred = forward(p,x)
    error = pred-y
    du,dv = error*p[4]*(1-u*u), error*p[5]*(1-v*v)
    return [du*x,du,dv*x,dv,error*u,error*v,error]


def check():
    n = 0
    step = 1e-5
    rows = [(-1,0.2),(-0.5,-0.2),(0,0.0),(0.5,0.4),(1,0.8)]
    for seed in range(48):
        p = [(((seed+1)*(j+3)+j*j)%31-15)/20 for j in range(7)]
        for x,y in rows:
            for k,g in enumerate(grad(p,x,y)):
                a,b = p[:],p[:]
                a[k] += step
                b[k] -= step
                oracle = (loss(a,x,y)-loss(b,x,y))/(2*step)
                assert abs(oracle-g) < 1e-8
                n += 1
    return n


def demo():
    p = [0.4,-0.3,-0.2,0.1,0.4,-0.2,-0.1]
    x,y = 0.6,0.8
    q = [v-0.1*g for v,g in zip(p,grad(p,x,y))]
    before,after = loss(p,x,y),loss(q,x,y)
    assert after < before
    return before,after


if __name__ == "__main__":
    print(f"finite-difference comparisons: {check()}")
    a,b=demo()
    print(f"one training example: loss {a:.6f} -> {b:.6f}")
