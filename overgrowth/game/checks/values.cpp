// SPDX-License-Identifier: Apache-2.0
// The reference objects only use SDK operations. The other side switches
// back and forth between both implementations, including after moves.
#include <cassert>
#include <cstdint>
#include <cstdio>
#include <new>
#include <string>
#include <utility>

using Str = std::string;
struct Span { const char* p; size_t n; };

extern "C" {
Span lich_std_string(const Str*);
void lich_std_create(Str*, const char*, size_t);
void lich_std_assign(Str*, const char*, size_t);
Str* extend(Str*, const char*, size_t);
void move_create(Str*, Str*);
Str* move_assign(Str*, Str*);
void dispose(Str*);
void text_op(unsigned, Str*, const void*, size_t, size_t);
void join_text(unsigned, Str*, const void*, const void*);
}

static unsigned state = 0xcb78c3f1;
static unsigned draw() {
    state ^= state << 13;
    state ^= state >> 17;
    state ^= state << 5;
    return state;
}
static void check(const Str& expected, const Str& actual) {
    auto span = lich_std_string(&actual);
    assert(span.p == actual.data() && span.n == actual.size());
    assert(expected == actual && span.p[span.n] == 0);
    assert(expected.capacity() == actual.capacity());
}
static void strings() {
    char bytes[4096];
    for (char& c: bytes) c = static_cast<char>(draw());
    constexpr size_t edges[] = {0,1,2,7,13,14,15,16,17,28,29,30,31,32,33,63,89,127,4096};
    Str reference[9], rust[9];
    for (int i = 0; i < 250000; ++i) {
        int a = draw()%9, b = draw()%9;
        Str &x = reference[a], &y = reference[b], &p = rust[a], &q = rust[b];
        const auto n = edges[draw()%(sizeof(edges)/sizeof(size_t))];
        const auto start = draw()%(y.size()+1);
        const auto len = draw()%(y.size()+1-start);
        switch (x.size() > 16384 ? 0 : draw()%18) {
            case 0:
                x.~Str(); new (&x) Str(bytes,n);
                if (draw()%2) dispose(&p); else p.~Str();
                lich_std_create(&p, n ? bytes : nullptr,n);
                break;
            case 1:
                x.assign(bytes,n);
                lich_std_assign(&p, n ? bytes : nullptr, n);
                break;
            case 2:
                x.assign(y.data()+start, len);
                lich_std_assign(&p, q.data()+start,len);
                break;
            case 3:
                x.append(y.data()+start,len);
                assert(&p == extend(&p,q.data()+start,len));
                break;
            case 4:
                x.append(bytes,n);
                assert(&p == extend(&p,n ? bytes : nullptr,n));
                break;
            case 5:
                x = std::move(y);
                assert(&p == move_assign(&p,&q));
                break;
            case 6:
                if (a != b) {
                    x.~Str(); new (&x) Str(std::move(y));
                    dispose(&p); move_create(&p,&q);
                }
                break;
            case 7: x.swap(y); p.swap(q); break;
            case 8: x.resize(n,'X'); p.resize(n,'X'); break;
            case 9: x.shrink_to_fit(); p.shrink_to_fit(); break;
            case 10:
                x.append(x.data(), x.size());
                extend(&p,p.data(),p.size());
                break;
            case 11: {
                size_t pos = draw()%(x.size()+1);
                x.insert(pos,y);
                text_op(11,&p,&q,pos,n);
                break;
            }
            case 12: {
                size_t pos = draw()%(x.size()+1);
                x.insert(pos,y.c_str()+start);
                text_op(12,&p,q.c_str()+start,pos,n);
                break;
            }
            case 13: {
                size_t pos = draw()%(x.size()+1);
                x.replace(pos,n,y.c_str()+start);
                text_op(13,&p,q.c_str()+start,pos,n);
                break;
            }
            case 14: {
                size_t pos = draw()%(x.size()+1);
                x.erase(pos,n);
                text_op(14,&p,&q,pos,n);
                break;
            }
            case 15: x.resize(n); text_op(15,&p,&q,0,n); break;
            case 16: x.push_back(char(n)); text_op(16,&p,&q,0,n); break;
            case 17: if (!x.empty()) { x.pop_back(); text_op(17,&p,&q,0,n); } break;
        }
        check(x,p);
        check(y,q);
    }
    puts("Verified 250000 interleaved SDK string operations including moves and aliasing");
}

#include <cstring>
static void concatenation() {
    alignas(Str) unsigned char bytes[sizeof(Str)];
    auto* out = reinterpret_cast<Str*>(bytes);
    for (int i=0; i<12000; ++i) {
        Str first(draw()%120,char(draw())), second(draw()%80,char(draw()));
        first += "abc";
        second += "12";
        for (int op=0; op<8; ++op) {
            Str a=first, b=second, p=first, q=second;
            if (draw()%2) { b.reserve(200); q.reserve(200); }
            if (draw()%2) { a.reserve(200); p.reserve(200); }
            auto apply = [&]() -> Str {
                switch (op) {
                case 0: return std::move(a) + b.c_str();
                case 1: return a.c_str() + b;
                case 2: return a + b.c_str();
                case 3: return a.c_str() + std::move(b);
                case 4: return std::move(a) + b;
                case 5: return std::move(a) + std::move(b);
                case 6: return a + b;
                default: return a + std::move(b);
                }
            };
            Str expected = apply();
            join_text(op, out,
                op==1 || op==3 ? static_cast<const void*>(p.c_str()) : &p,
                op==0 || op==2 ? static_cast<const void*>(q.c_str()) : &q);
            check(expected,*out);
            check(a,p);
            check(b,q);
            out->~Str();
        }
        unsigned bits = draw();
        float value;
        std::memcpy(&value,&bits,sizeof(bits));
        join_text(8,out,&value,nullptr);
        check(std::to_string(value),*out);
        out->~Str();
    }
    puts("Verified 96000 string concatenations and 12000 floating point conversions");
}

#include <sstream>
#include <vector>

extern "C" std::ostream* lich_sdk_basic_ostream_append_v3(std::ostream* out, float n) {
    return &(*out << n);
}
extern "C" std::ostream* lich_sdk_std_append(std::ostream* out, const char* p) {
    return &(*out << p);
}
extern "C" void compose(void*, const void*, const void*, int);
using Vec = std::vector<unsigned>;
static void pairs() {
    for (unsigned i = 0; i < 25000; ++i) {
        Str a(draw()%76,'a'), b(draw()%32,'b');
        if (!a.empty() && (i%2)) a[draw()%a.size()] = 0;
        auto expected = std::make_pair(a,b);
        const char* c = a.c_str();
        alignas(16) unsigned char buffer[64];
        auto strings = reinterpret_cast<std::pair<Str,Str>*>(buffer);
        compose(buffer,&a,&b,0);
        assert(*strings == expected);
        compose(buffer,nullptr,nullptr,9);
        compose(buffer,a.c_str(),b.c_str(),2);
        assert(strings->first == c && strings->second == b);
        strings->~pair();
        compose(buffer,&c,&b,3);
        assert(strings->first == c && strings->second == b);
        compose(buffer,nullptr,nullptr,9);
        auto source = std::make_pair(c,b);
        compose(buffer,&source,nullptr,6);
        assert(strings->first == c && strings->second == b && source.second.empty());
        strings->~pair();
        Vec indices(draw()%45,draw());
        auto original = indices;
        auto array = reinterpret_cast<std::pair<unsigned,Vec>*>(buffer);
        compose(buffer,&i,&indices,4);
        assert(array->first == i && array->second == indices && original == indices);
        if (!indices.empty()) assert(array->second.data() != indices.data());
        compose(buffer,nullptr,nullptr,11);
        auto named = reinterpret_cast<std::pair<Str,Vec>*>(buffer);
        compose(buffer,&a,&indices,5);
        assert(named->first == a && named->second == original && indices.empty());
        compose(buffer,nullptr,nullptr,10);
        compose(buffer,&a,&b,1);
        assert(*strings == expected && a.empty() && b.empty());
        strings->~pair();
        auto empty = reinterpret_cast<std::pair<Str,unsigned>*>(buffer);
        compose(buffer,nullptr,nullptr,7);
        assert(empty->first.empty() && empty->second == 0);
        empty->~pair();
        const unsigned char tag = draw();
        compose(buffer,&tag,&i,8);
        auto flag = reinterpret_cast<std::pair<unsigned char,unsigned>*>(buffer);
        assert(flag->first == tag && flag->second == i);

        std::ostringstream normal, port;
        if (i%3 == 0) { normal << std::fixed; port << std::fixed; }
        if (i%3 == 1) { normal << std::scientific; port << std::scientific; }
        normal.precision(i%10); port.precision(i%10);
        float vec[] = {float(draw())/73.f,-float(draw())/719.f,-0.f};
        normal << "vec3(" << vec[0] << ", " << vec[1] << ", " << vec[2] << ")";
        compose(static_cast<std::ostream*>(&port),vec,nullptr,12);
        assert(normal.str() == port.str());
    }
    puts("Verified 225000 pair constructions and 25000 vector stream insertions");
}

int main() {
    strings();
    concatenation();
    pairs();
}
