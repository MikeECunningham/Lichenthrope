//! AngelScript 2.32 instruction layout, altered from angelscript.h.
//! Copyright Andreas Jonsson. See LICENSE. The build verifies every row
//! against the targeted SDK. Operand widths and stack changes use 32-bit
//! words. A stack delta of 65535 means the emitter supplies the actual value.
#![allow(dead_code)]

const WIDTHS: [u8; 21] = [
    0, 1, 1, 1, 2, 2, 3, 3, 2, 3, 2, 1, 2, 3, 2, 2, 4, 3, 2, 3, 3,
];

#[derive(Clone, Copy)]
pub(super) struct Layout {
    pub(super) form: u32,
    pub(super) stack_delta: i32,
    pub(super) words: i32,
}
impl Layout {
    const fn new(form: u32, stack_delta: i32) -> Self {
        Self {
            form,
            stack_delta,
            words: WIDTHS[form as usize] as i32,
        }
    }
}

const TABLE: [Layout; 256] = {
    let mut result = [Layout::new(0, 0); 256];
    result[0] = Layout::new(1, -2); // PopPtr
    result[1] = Layout::new(6, 2); // PshGPtr
    result[2] = Layout::new(4, 1); // PshC4
    result[3] = Layout::new(11, 1); // PshV4
    result[4] = Layout::new(11, 2); // PSF
    result[5] = Layout::new(1, 0); // SwapPtr
    result[6] = Layout::new(11, 0); // NOT
    result[7] = Layout::new(6, 1); // PshG4
    result[8] = Layout::new(9, 0); // LdGRdR4
    result[9] = Layout::new(4, 65535); // CALL
    result[10] = Layout::new(2, 65535); // RET
    result[11] = Layout::new(4, 0); // JMP
    result[12] = Layout::new(4, 0); // JZ
    result[13] = Layout::new(4, 0); // JNZ
    result[14] = Layout::new(4, 0); // JS
    result[15] = Layout::new(4, 0); // JNS
    result[16] = Layout::new(4, 0); // JP
    result[17] = Layout::new(4, 0); // JNP
    result[18] = Layout::new(1, 0); // TZ
    result[19] = Layout::new(1, 0); // TNZ
    result[20] = Layout::new(1, 0); // TS
    result[21] = Layout::new(1, 0); // TNS
    result[22] = Layout::new(1, 0); // TP
    result[23] = Layout::new(1, 0); // TNP
    result[24] = Layout::new(11, 0); // NEGi
    result[25] = Layout::new(11, 0); // NEGf
    result[26] = Layout::new(11, 0); // NEGd
    result[27] = Layout::new(1, 0); // INCi16
    result[28] = Layout::new(1, 0); // INCi8
    result[29] = Layout::new(1, 0); // DECi16
    result[30] = Layout::new(1, 0); // DECi8
    result[31] = Layout::new(1, 0); // INCi
    result[32] = Layout::new(1, 0); // DECi
    result[33] = Layout::new(1, 0); // INCf
    result[34] = Layout::new(1, 0); // DECf
    result[35] = Layout::new(1, 0); // INCd
    result[36] = Layout::new(1, 0); // DECd
    result[37] = Layout::new(11, 0); // IncVi
    result[38] = Layout::new(11, 0); // DecVi
    result[39] = Layout::new(11, 0); // BNOT
    result[40] = Layout::new(8, 0); // BAND
    result[41] = Layout::new(8, 0); // BOR
    result[42] = Layout::new(8, 0); // BXOR
    result[43] = Layout::new(8, 0); // BSLL
    result[44] = Layout::new(8, 0); // BSRL
    result[45] = Layout::new(8, 0); // BSRA
    result[46] = Layout::new(18, -2); // COPY
    result[47] = Layout::new(6, 2); // PshC8
    result[48] = Layout::new(11, 2); // PshVPtr
    result[49] = Layout::new(1, 0); // RDSPtr
    result[50] = Layout::new(14, 0); // CMPd
    result[51] = Layout::new(14, 0); // CMPu
    result[52] = Layout::new(14, 0); // CMPf
    result[53] = Layout::new(14, 0); // CMPi
    result[54] = Layout::new(5, 0); // CMPIi
    result[55] = Layout::new(5, 0); // CMPIf
    result[56] = Layout::new(5, 0); // CMPIu
    result[57] = Layout::new(11, 0); // JMPP
    result[58] = Layout::new(1, -2); // PopRPtr
    result[59] = Layout::new(1, 2); // PshRPtr
    result[60] = Layout::new(2, 3); // STR
    result[61] = Layout::new(4, 65535); // CALLSYS
    result[62] = Layout::new(4, 65535); // CALLBND
    result[63] = Layout::new(1, 0); // SUSPEND
    result[64] = Layout::new(16, 65535); // ALLOC
    result[65] = Layout::new(9, 0); // FREE
    result[66] = Layout::new(11, 0); // LOADOBJ
    result[67] = Layout::new(3, 0); // STOREOBJ
    result[68] = Layout::new(2, 0); // GETOBJ
    result[69] = Layout::new(6, -2); // REFCPY
    result[70] = Layout::new(1, 0); // CHKREF
    result[71] = Layout::new(2, 0); // GETOBJREF
    result[72] = Layout::new(2, 0); // GETREF
    result[73] = Layout::new(1, 2); // PshNull
    result[74] = Layout::new(3, 0); // ClrVPtr
    result[75] = Layout::new(6, 2); // OBJTYPE
    result[76] = Layout::new(4, 1); // TYPEID
    result[77] = Layout::new(12, 0); // SetV4
    result[78] = Layout::new(9, 0); // SetV8
    result[79] = Layout::new(18, 0); // ADDSi
    result[80] = Layout::new(10, 0); // CpyVtoV4
    result[81] = Layout::new(10, 0); // CpyVtoV8
    result[82] = Layout::new(11, 0); // CpyVtoR4
    result[83] = Layout::new(11, 0); // CpyVtoR8
    result[84] = Layout::new(17, 0); // CpyVtoG4
    result[85] = Layout::new(3, 0); // CpyRtoV4
    result[86] = Layout::new(3, 0); // CpyRtoV8
    result[87] = Layout::new(9, 0); // CpyGtoV4
    result[88] = Layout::new(11, 0); // WRTV1
    result[89] = Layout::new(11, 0); // WRTV2
    result[90] = Layout::new(11, 0); // WRTV4
    result[91] = Layout::new(11, 0); // WRTV8
    result[92] = Layout::new(3, 0); // RDR1
    result[93] = Layout::new(3, 0); // RDR2
    result[94] = Layout::new(3, 0); // RDR4
    result[95] = Layout::new(3, 0); // RDR8
    result[96] = Layout::new(6, 0); // LDG
    result[97] = Layout::new(11, 0); // LDV
    result[98] = Layout::new(6, 2); // PGA
    result[99] = Layout::new(14, 0); // CmpPtr
    result[100] = Layout::new(11, 2); // VAR
    result[101] = Layout::new(11, 0); // iTOf
    result[102] = Layout::new(11, 0); // fTOi
    result[103] = Layout::new(11, 0); // uTOf
    result[104] = Layout::new(11, 0); // fTOu
    result[105] = Layout::new(11, 0); // sbTOi
    result[106] = Layout::new(11, 0); // swTOi
    result[107] = Layout::new(11, 0); // ubTOi
    result[108] = Layout::new(11, 0); // uwTOi
    result[109] = Layout::new(10, 0); // dTOi
    result[110] = Layout::new(10, 0); // dTOu
    result[111] = Layout::new(10, 0); // dTOf
    result[112] = Layout::new(10, 0); // iTOd
    result[113] = Layout::new(10, 0); // uTOd
    result[114] = Layout::new(10, 0); // fTOd
    result[115] = Layout::new(8, 0); // ADDi
    result[116] = Layout::new(8, 0); // SUBi
    result[117] = Layout::new(8, 0); // MULi
    result[118] = Layout::new(8, 0); // DIVi
    result[119] = Layout::new(8, 0); // MODi
    result[120] = Layout::new(8, 0); // ADDf
    result[121] = Layout::new(8, 0); // SUBf
    result[122] = Layout::new(8, 0); // MULf
    result[123] = Layout::new(8, 0); // DIVf
    result[124] = Layout::new(8, 0); // MODf
    result[125] = Layout::new(8, 0); // ADDd
    result[126] = Layout::new(8, 0); // SUBd
    result[127] = Layout::new(8, 0); // MULd
    result[128] = Layout::new(8, 0); // DIVd
    result[129] = Layout::new(8, 0); // MODd
    result[130] = Layout::new(13, 0); // ADDIi
    result[131] = Layout::new(13, 0); // SUBIi
    result[132] = Layout::new(13, 0); // MULIi
    result[133] = Layout::new(13, 0); // ADDIf
    result[134] = Layout::new(13, 0); // SUBIf
    result[135] = Layout::new(13, 0); // MULIf
    result[136] = Layout::new(16, 0); // SetG4
    result[137] = Layout::new(1, 0); // ChkRefS
    result[138] = Layout::new(11, 0); // ChkNullV
    result[139] = Layout::new(4, 65535); // CALLINTF
    result[140] = Layout::new(11, 0); // iTOb
    result[141] = Layout::new(11, 0); // iTOw
    result[142] = Layout::new(12, 0); // SetV1
    result[143] = Layout::new(12, 0); // SetV2
    result[144] = Layout::new(4, -2); // Cast
    result[145] = Layout::new(10, 0); // i64TOi
    result[146] = Layout::new(10, 0); // uTOi64
    result[147] = Layout::new(10, 0); // iTOi64
    result[148] = Layout::new(10, 0); // fTOi64
    result[149] = Layout::new(11, 0); // dTOi64
    result[150] = Layout::new(10, 0); // fTOu64
    result[151] = Layout::new(11, 0); // dTOu64
    result[152] = Layout::new(10, 0); // i64TOf
    result[153] = Layout::new(10, 0); // u64TOf
    result[154] = Layout::new(11, 0); // i64TOd
    result[155] = Layout::new(11, 0); // u64TOd
    result[156] = Layout::new(11, 0); // NEGi64
    result[157] = Layout::new(1, 0); // INCi64
    result[158] = Layout::new(1, 0); // DECi64
    result[159] = Layout::new(11, 0); // BNOT64
    result[160] = Layout::new(8, 0); // ADDi64
    result[161] = Layout::new(8, 0); // SUBi64
    result[162] = Layout::new(8, 0); // MULi64
    result[163] = Layout::new(8, 0); // DIVi64
    result[164] = Layout::new(8, 0); // MODi64
    result[165] = Layout::new(8, 0); // BAND64
    result[166] = Layout::new(8, 0); // BOR64
    result[167] = Layout::new(8, 0); // BXOR64
    result[168] = Layout::new(8, 0); // BSLL64
    result[169] = Layout::new(8, 0); // BSRL64
    result[170] = Layout::new(8, 0); // BSRA64
    result[171] = Layout::new(14, 0); // CMPi64
    result[172] = Layout::new(14, 0); // CMPu64
    result[173] = Layout::new(2, 0); // ChkNullS
    result[174] = Layout::new(1, 0); // ClrHi
    result[175] = Layout::new(6, 0); // JitEntry
    result[176] = Layout::new(11, 65535); // CallPtr
    result[177] = Layout::new(6, 2); // FuncPtr
    result[178] = Layout::new(18, 0); // LoadThisR
    result[179] = Layout::new(11, 2); // PshV8
    result[180] = Layout::new(8, 0); // DIVu
    result[181] = Layout::new(8, 0); // MODu
    result[182] = Layout::new(8, 0); // DIVu64
    result[183] = Layout::new(8, 0); // MODu64
    result[184] = Layout::new(19, 0); // LoadRObjR
    result[185] = Layout::new(19, 0); // LoadVObjR
    result[186] = Layout::new(9, 0); // RefCpyV
    result[187] = Layout::new(4, 0); // JLowZ
    result[188] = Layout::new(4, 0); // JLowNZ
    result[189] = Layout::new(12, 0); // AllocMem
    result[190] = Layout::new(20, 0); // SetListSize
    result[191] = Layout::new(5, 2); // PshListElmnt
    result[192] = Layout::new(20, 0); // SetListType
    result[193] = Layout::new(8, 0); // POWi
    result[194] = Layout::new(8, 0); // POWu
    result[195] = Layout::new(8, 0); // POWf
    result[196] = Layout::new(8, 0); // POWd
    result[197] = Layout::new(8, 0); // POWdi
    result[198] = Layout::new(8, 0); // POWi64
    result[199] = Layout::new(8, 0); // POWu64
    result[200] = Layout::new(4, -3); // Thiscall1

    // The intervening reserved slots have no operands or stack effect.
    result[251] = Layout::new(2, 0); // VarDecl
    result[252] = Layout::new(0, 0); // Block
    result[253] = Layout::new(5, 0); // ObjInfo
    result[254] = Layout::new(0, 0); // LINE
    result[255] = Layout::new(0, 0); // LABEL
    result
};

#[inline]
pub(super) const fn layout(op: usize) -> Layout {
    TABLE[op]
}

pub(super) const fn execution_widths() -> [u8; 201] {
    let mut words = [0; 201];
    let mut i = 0;
    while i < words.len() {
        let n = layout(i).words;
        assert!(n > 0);
        words[i] = n as u8;
        i += 1;
    }
    words
}
