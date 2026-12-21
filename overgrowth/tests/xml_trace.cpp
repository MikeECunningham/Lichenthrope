// Only the fixture owns the documents. The game importer must preserve
// both the node identity and the parser's diagnostics for the same input.
#include <tinyxml.h>
#include <cassert>
#include <iostream>
#include <string>
extern "C" void verify_xml(TiXmlDocument *, const char *, const char *, const char *, int, std::string *, std::string *, TiXmlDocument *);
extern "C" void verify_tree(TiXmlDocument *, const char *, std::string *, std::string *, std::string *);
extern "C" void init_xml_text(void*, const void*, bool);
extern "C" void verify_declaration(TiXmlNode* node) {
    auto* declaration = node->ToDeclaration();
    assert(declaration && std::string(declaration->Version()) == "1.0");
}

static void text_nodes() {
    for (const auto& value : {std::string(), std::string("a\0b", 3), std::string(77, '&')}) {
        for (bool counted : {false, true}) {
            void* storage = ::operator new(sizeof(TiXmlText));
            const void* source = counted ? static_cast<const void*>(&value) : value.c_str();
            init_xml_text(storage, source, counted);
            TiXmlNode* base = static_cast<TiXmlText*>(storage);
            auto* text = base->ToText();
            assert(text && text->Parent() == nullptr && !text->CDATA());
            auto expected = counted ? value : std::string(value.c_str());
            assert(text->ValueStr() == expected);
            TiXmlNode* clone = base->Clone();
            delete base;
            // TinyXML CopyTo uses c_str() even for a counted source.
            // Compare the clone with the library's own clone, then make
            // the original behavior for embedded zero bytes explicit.
            TiXmlText native(expected);
            TiXmlNode* reference = native.Clone();
            assert(clone && clone->ToText() && clone->ValueStr() == reference->ValueStr());
            assert(clone->ValueStr() == std::string(expected.c_str()));
            delete reference;
            delete clone;
        }
    }
}

int main() {
    text_nodes();
    const char *mutations[] = {
        "<broken>", "<one>\n <two/>\n </three>", "<root a='unterminated",
        "<?xml version=\"1.0\"?>\n<!--test--><root/>", "",
        "<root attr='&amp;'/>", "\n\n<bad></mismatch>"
    };
    for (auto input : mutations) {
        TiXmlDocument ref, game, reload;
        ref.Parse(input);
        std::string path = "sample.xml", attr;
        verify_xml(&game, input, ref.ErrorDesc(), ref.Value(), ref.ErrorRow(), &path, &attr, &reload);
        assert(game.Error() == ref.Error());
    }
    const std::string name(320, 'R');
    std::string source = "<?xml version='1.0'?>\n<Root>\n  <Place name='" + name +
                          "' offset='-2.5' invalid='bad'/> <Marker/></Root>";
    std::string path = "placement.xml", value = "unchanged", key = "Place";
    TiXmlDocument game;
    verify_tree(&game, source.c_str(), &value, &key, &path);
    assert(value == name);
    TiXmlDocument reloaded;
    assert(reloaded.LoadFile(path.c_str()));
    assert(reloaded.RootElement()->FirstChildElement("Edited"));
    std::cout << "Verified both text constructors, virtual deletion, XML diagnostics, handles, attributes and file round trip\n";
}
