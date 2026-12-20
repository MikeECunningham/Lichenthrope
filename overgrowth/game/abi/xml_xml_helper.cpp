// ABI storage, native library calls and class dispatch for XML/xml_helper.
// Game logic lives in ../src/xml/xml_helper.rs.
#include "support.h"

//-----------------------------------------------------------------------------
//           Name: xml_helper.cpp
//      Developer: Wolfire Games LLC
//    Description:
//        License: Read below
//-----------------------------------------------------------------------------
//
//   Copyright 2022 Wolfire Games LLC
//
//   Licensed under the Apache License, Version 2.0 (the "License");
//   you may not use this file except in compliance with the License.
//   You may obtain a copy of the License at
//
//       http://www.apache.org/licenses/LICENSE-2.0
//
//   Unless required by applicable law or agreed to in writing, software
//   distributed under the License is distributed on an "AS IS" BASIS,
//   WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or implied.
//   See the License for the specific language governing permissions and
//   limitations under the License.
//
//-----------------------------------------------------------------------------

#include <Internal/error.h>
#include <Internal/common.h>
#include <Internal/filesystem.h>

#include <Memory/allocation.h>
#include <XML/xml_helper.h>
#include <Compat/fileio.h>


namespace { namespace check_ALLOCATION_STACK { using lc_type=Allocation; static_assert(__builtin_offsetof(lc_type, stack)==0, "Check ALLOCATION_STACK offset"); } }

// TinyXML's STL layout and virtual casts are part of the external SDK.
#include "method.h"
namespace {
using XmlResult = lich_method::Field;
using AsXmlElement = TiXmlElement* (TiXmlNode::*)();
using AsXmlDeclaration = TiXmlDeclaration* (TiXmlNode::*)();
}
LICH_SLOT(xml, parse, TiXmlDocument, &TiXmlDocument::Parse, XmlResult::address, XmlResult::address, XmlResult::address, XmlResult::word);
LICH_SLOT(xml, ti_xml_node_to_element, TiXmlNode, static_cast<AsXmlElement>(&TiXmlNode::ToElement), XmlResult::address);
LICH_SLOT(xml, ti_xml_node_to_declaration, TiXmlNode, static_cast<AsXmlDeclaration>(&TiXmlNode::ToDeclaration), XmlResult::address);
static_assert(TIXML_DEFAULT_ENCODING==0 && TIXML_SUCCESS==0 && TIXML_NO_ATTRIBUTE==1, "TinyXML query API");
static_assert(sizeof(TiXmlHandle)==sizeof(void*) && sizeof(std::string)==32, "TinyXML STL layout");
#define XML_FIELD(type, field, offset) static_assert(__builtin_offsetof(type,field)==offset, #type "." #field)
XML_FIELD(TiXmlHandle,node,0);
XML_FIELD(TiXmlBase,location.row,8);
XML_FIELD(TiXmlNode,firstChild,40);
XML_FIELD(TiXmlNode,value,56);
XML_FIELD(TiXmlNode,next,96);
XML_FIELD(TiXmlDeclaration,version,104);
XML_FIELD(TiXmlAttribute,name,32);
XML_FIELD(TiXmlAttribute,value,64);
XML_FIELD(TiXmlAttribute,next,104);
XML_FIELD(TiXmlElement,attributeSet.sentinel,104);
XML_FIELD(TiXmlDocument,error,104);
XML_FIELD(TiXmlDocument,errorDesc,112);
XML_FIELD(TiXmlDocument,errorLocation.row,148);
#undef XML_FIELD
