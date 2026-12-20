// Link the reference game instead of the Rust game crate for this comparison only.
// Copyright 2022 Wolfire Games LLC. Apache-2.0.
// ScriptParam is a non-trivial C++ value, including its editor description.
#include <Scripting/scriptparams.h>
#include <Online/online.h>
static_assert(ScriptParam::FLOAT==1 && ScriptParam::INT==2 && ScriptParam::OTHER==4,"script value tags");
static_assert(ScriptParamEditorType::UNDEFINED==0 && ScriptParamEditorType::CUSTOM_WINDOW_LAUNCHER==7,
              "editor types");
extern "C" {
void lich_param_string(ScriptParams* params,const std::string* key,const std::string* text,
                        int editor,const std::string* details) {
    ScriptParam value;
    value.SetString(*text);
    value.editor().SetType(static_cast<ScriptParamEditorType::Type>(editor));
    value.editor().SetDetails(*details);
    params->InsertScriptParam(*key,value);
}
void lich_param_number(ScriptParams* params,const std::string* key,int number,float real,bool is_real,
                        int editor,const std::string* details) {
    ScriptParam value;
    if(is_real) value.SetFloat(real); else value.SetInt(number);
    value.editor().SetDetails(*details);
    value.editor().SetType(static_cast<ScriptParamEditorType::Type>(editor));
    params->InsertScriptParam(*key,value);
}
}
