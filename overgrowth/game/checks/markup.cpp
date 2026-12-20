// Same caller for the Overdone library and the Rust document model.
#include <tinyxml.h>
#include <cstdio>
#include <cstdlib>
#include <cstring>
#include <fstream>
#include <iostream>
#include <string>
#include <cstdint>

struct Digest {
    uint64_t state=14695981039346656037ull;
    void add(unsigned char byte) { state=(state^byte)*1099511628211ull; }
    void word(unsigned n) { for(int s=0;s<32;s+=8)add(n>>s); }
    void text(const std::string& s) { word(s.size()); for(unsigned char c:s)add(c); }
};

struct Dump {
    uint32_t nodes=0, attributes=0;
    Digest data, location, output;
    bool detail=false;
    void walk(const TiXmlNode* node) {
        ++nodes;
        data.word(node->Type());
        data.text(node->ValueStr());
        location.word(node->Row());
        location.word(node->Column());
        if(detail) std::cout << nodes << " (" << node->Row() << "," << node->Column()
                              << ") " << node->Type() << ' ' << node->ValueStr().substr(0,100) << '\n';
        if(auto* e=node->ToElement()) {
            auto* attr=e->FirstAttribute();
            for(;attr;attr=attr->Next()){
                ++attributes;
                data.text(attr->Name());
                data.text(attr->Value());
                location.word(attr->Row());
                location.word(attr->Column());
                if(detail) std::cout << "   (" << attr->Row() << "," << attr->Column()
                                     << ") " << attr->Name() << '=' << std::string(attr->Value()).substr(0,100) << '\n';
            }
        }
        if(auto* text=node->ToText()) data.word(text->CDATA());
        if(auto* decl=node->ToDeclaration()) {
            data.text(decl->Version());
            data.text(decl->Encoding());
            data.text(decl->Standalone());
        }
        for(auto* n=node->FirstChild();n;n=n->NextSibling()) {
            if(n->Parent()!=node)std::abort();
            if(n->NextSibling() && n->NextSibling()->PreviousSibling()!=n)std::abort();
            walk(n);
        }
        data.word(0xffffffff);
    }
    void save(TiXmlDocument* doc) {
        if(!doc->SaveFile("out.xml"))std::abort();
        std::ifstream f("out.xml", std::ios::binary);
        char bytes[16384];
        while(f) {
            f.read(bytes,sizeof bytes);
            for(int i=0;i<f.gcount();++i)output.add(bytes[i]);
        }
    }
};

static void edited() {
    auto* doc=new TiXmlDocument("draft");
    auto* title=new TiXmlDeclaration("1.0","UTF-8","");
    doc->LinkEndChild(title);
    auto* objects=new TiXmlElement("Objects");
    doc->LinkEndChild(objects);
    for(int i=-10;i<10;++i){
        auto* e=new TiXmlElement("item");
        e->SetAttribute("label","sword \"story\" & <gear>");
        e->SetAttribute("slot",i);
        e->SetDoubleAttribute("strength",i*123.456789);
        e->SetAttribute("id","42");
        e->SetAttribute("id",i+11);
        auto* text=new TiXmlText(i%2 ? "rope + harness" : "ax");
        text->SetCDATA((i%3)==0);
        e->LinkEndChild(text);
        TiXmlNode* copy=objects->InsertEndChild(*e);
        if(!copy || copy==e)std::abort();
        e->SetAttribute("slot",1000);
        delete static_cast<TiXmlBase*>(e);
    }
    auto* dst=new TiXmlDocument();
    *dst=*doc;
    delete static_cast<TiXmlBase*>(doc);
    auto* root=dst->FirstChildElement("Objects");
    TiXmlNode* iter=nullptr;
    if(!root || root!=dst->FirstChild("Objects"))std::abort();
    int i=-10;
    for(auto* e=root->FirstChildElement();e;e=e->NextSiblingElement("item")){
        iter=root->IterateChildren("item",iter);
        int slot=0;
        double power=0;
        if(iter!=e || e->QueryIntAttribute("slot",&slot)!=TIXML_SUCCESS || slot!=i++
           || e->QueryDoubleAttribute("strength",&power)!=TIXML_SUCCESS
           || e->QueryIntAttribute("label",&slot)!=TIXML_WRONG_TYPE
           || e->QueryIntAttribute("missing",&slot)!=TIXML_NO_ATTRIBUTE)std::abort();
        std::cout << e->GetText() << ' ' << e->Attribute("id") << ' ' << power << '\n';
    }
    if(i!=10)std::abort();
    Dump d;
    d.walk(dst);
    d.save(dst);
    std::cout << "edited " << d.data.state << ' ' << d.location.state << ' ' << d.output.state << '\n';
    delete static_cast<TiXmlBase*>(dst);
}

int main(int argc,char** argv) {
    if(argc>1 && !std::strcmp(argv[1],"edit")) {edited();return 0;}
    std::string path;
    while(std::getline(std::cin,path)) {
        TiXmlDocument *doc=new TiXmlDocument();
        bool ok=doc->LoadFile(path.c_str());
        Dump d;
        d.detail=argc>1;
        d.walk(doc);
        if(ok)d.save(doc);
        std::cout << ok << ' ' << doc->ErrorId() << ' ' << doc->ErrorRow() << ' '
                  << doc->ErrorCol() << ' ' << d.nodes << ' ' << d.attributes << ' '
                  << d.data.state << ' ' << d.location.state << ' ' << d.output.state << std::endl;
        delete static_cast<TiXmlBase*>(doc);
    }
}
