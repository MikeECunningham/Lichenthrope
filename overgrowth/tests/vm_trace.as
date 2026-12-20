// This file is compiled with optimization both enabled and disabled.
// Mix every result into an externally-observable trace rather than assuming
// that two interpreters producing the same final globals did the same work.
import int imported(int seed) from "dependency";

funcdef int Calc(int x);
int calls = 0;

int child(int seed) {
    calls++;
    return (seed * 119) ^ calls;
}

class Counter {
    int state;
    Counter(int value) { state = value; }
    int transform(int x) { return state + x; }
}

interface Observer {
    int transform(int x);
}

class Derived : Counter, Observer {
    Derived(int value) { super(value); }
    int transform(int x) override {
        state ^= x;
        return state * 3;
    }
}

int callback(Calc@ f, int v) { return f(v); }
int throughInterface(Observer@ o, int v) { return o.transform(v); }

int recurse(int n, int hash, Counter@ handle) {
    if (n == 0) return handle.transform(hash);
    Counter@ next = n % 9 == 0 ? Counter(n) : handle;
    int sum = recurse(n - 1, hash + n, next);
    return (sum * 3) ^ handle.state;
}

bool jumpHeld(int down) { return sample(down); }
void nativeCalls(int seed) {
    int pressed = jumpHeld(seed & 1) ? 1 : 0;
    int small = int(narrow(seed)) + int(shorten(seed)) * 7;
    Point a = point(1.25,2.5,3.75), b = point(2.0,4.5,8.25);
    Wide wide = makeWide(uint(seed),uint(small),uint(hidden(seed)));
    double stack = spill(seed,1.5,2,2.25,3,3.625,4,4.5,5,5.25,6,6.5,7,7.5,8,8.25,9.5,10,10.25,11.5);
    emit(pressed + (probe.plus(seed)-probe.sub(seed))*3 + a.last(small), unpackWide(wide),
         mixPoint(a,b)+b.first(2.25), stack);
    Point extra = a.combine(0.5f, uint(seed));
    emit(readValue(callValue(seed))+genericValue(Value(13)), generic(seed,unpackWide(wide)),
         mixPoint(extra,b), probe.before(seed)-probe.after(seed));
}
int64 main(int seed) {
    nativeCalls(seed);
    uint u = uint(seed * 148391 + 13579);
    int i = int(u ^ 0x87654321);
    int8 b = int8(i); uint8 ub = uint8(u);
    int16 s = int16(i); uint16 us = uint16(u);
    int64 wide = int64(i) << (uint(seed) & 63);
    uint64 big = (uint64(u) << 35) ^ uint64(wide);
    double d = double(i) * 0.25 + double(u / 5);
    float f = float(seed) / 5.0f;
    for(int j=0; j<7; ++j) {
        ++b; --ub; --s; ++us; ++wide; --big; ++f; --d;
        wide ^= int64(b) + int64(ub) - int64(s) - int64(us);
        big = ((big ^ (big >> 7)) + uint64(wide)) * 177;
        wide = int64(big | (big << 3)) / (j + 1) + (wide % (j + 2));
        big -= (big % uint64(77777)) + (big / uint64(17));
        if (wide < 0 || big > uint64(1)<<60) { big ^= uint64(-wide); }
        d = ((d - double(j)) * 5.0) % 321.125;
        f = (f * 1.5f + float(j)) % 75.25f;
        i += int(float(u)) ^ int(d) ^ int(f) ^ int(uint16(s));
        u = (u ^ uint(i)) / (uint(j) + 1) + u % 17;
        emit(wide, big, f, d);
    }
    int power = int(seed & 7);
    emit((-2)**power, uint(5)**uint(power), (-0.75f)**float(power), d**power);
    emit(int64(-4)**int64(power), uint64(3)**uint64(power), float(big), double(wide));
    Derived@ obj = Derived(seed);
    Observer@ iface = obj;
    Counter@ other = cast<Counter>(iface);
    array<Counter@> handles = {obj, @other, Counter(i), null};
    @handles[3] = @handles[1];
    @handles[1] = null;
    array<int> values = {i, seed, child(seed), other.state};
    Calc@ fn = child;
    Calc@ delegate = Calc(obj.transform);
    int total = 0;
    for (uint k = 0; k < handles.length(); ++k) {
        total += handles[k] is null ? values[k] : handles[k].transform(values[k]);
        total += callback(fn, values[k]) + callback(delegate, values[k]);
        total += throughInterface(iface, values[k]);
    }
    switch (seed & 7) {
        case 0: total++; break;
        case 1: total--; break;
        case 2: total *= -2; break;
        case 3: total /= 3; break;
        case 4: total ^= 81; break;
        case 5: total = ~total; break;
        default: total += 17;
    }
    total += imported(total) + nested(seed);
    return wide + total + recurse(seed & 255, total, obj);
}

int64 fault(int test) {
    int zero = test-test;
    if (test == 0) return 1/zero;
    if (test == 1) return int(0x80000000)%(zero-1);
    if (test == 2) return int64(0x8000000000000000)/(zero-1);
    if (test == 3) return int64(3.5f%float(zero));
    if (test == 4) return int64(4.0/double(zero));
    if (test == 5) return int64(3)**int64(test+40);
    if (test == 6) return uint(0)**uint(zero);
    if (test == 7) { Counter@ c; return c.transform(test); }
    if (test == 8) { Calc@ f; return f(test); }
    if (test == 9) { array<int> a; return a[test]; }
    if (test == 10) return recurse(5000, test, Counter(test));
    if (test == 11) return failGeneric();
    if (test == 12) return readValue(callValue(-1));
    if (test == 13) return readValue(callValue(-2));
    if (test == 14) return genericValue(Value(-3));
    return test;
}

uint64 resultBits() { return uint64(0xF0E1D2C3B4A59687); }
float resultFraction() { return -0.125f; }
double resultDouble() { return -0.03125; }
int resultCell = 314159;
int &resultReference() { return resultCell; }
Probe@ resultHandle() { return @probe; }
Point resultValue() { return point(2.0f, 3.0f, 4.0f); }
class ResultFactory {
    Point offset(float x, float y, float z) { return point(x, y, z); }
}

uint64 parameterLayout(uint8 a, uint16 b, uint c, uint64 d, float x, double y,
                       const int &in cell, Point p, Probe@ target) {
    return d ^ (uint64(a) << 56) ^ (uint64(b) << 40) ^ uint64(c)
        ^ uint64(x * 2 + y * 4 + p.first(1) + cell)
        ^ uint64(target.plus(17));
}
int callParameter(Calc@ fn, int x) { return fn(x); }
int squareParameter(int x) { return x*x; }

int interrupted(int abort) {
    int v = 159;
    requestInterrupt(abort);
    return v + 18;
}

// The call fails after constructing the arguments but before entering
// the callee. The compiler can reuse the first inner block's storage.
funcdef int Sink(Value val, Counter@ value, Calc@ fn);
int passNull(Sink@ sink) {
    Value outer(11);
    {
        Value expired(22);
        if (readValue(expired) != 22) return -1;
    }
    {
        Value fresh(33);
        return sink(fresh, Counter(44), squareParameter);
    }
}
int localNull() {
    Sink@ sink;
    return sink(Value(99), Counter(79), squareParameter);
}
int parameterNull() { return passNull(null); }
int lateFault(Value val, int d) {
    Value tmp(55);
    return readValue(tmp) / d;
}
int acceptedFault() { return lateFault(Value(7), 0); }

int genericResult() {
    Value value = mixed(0x82,0x9784,77,uint64(0xfedcba9876543210),-0.125f,0.5,612,@probe,Value(79));
    if (copyHandle(@probe) !is @probe) return -1;
    return readValue(value);
}
