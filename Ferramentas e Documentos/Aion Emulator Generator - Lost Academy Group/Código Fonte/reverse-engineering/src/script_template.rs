/// Ghidra Headless Java post-analysis script deployed into `Produto Compilado/ghidra/scripts/`.
/// Extracts program metadata, functions, symbols, strings, protocol xrefs, and structs as JSON.
pub const EXTRACT_AION_METADATA_JAVA: &str = r#"// ExtractAionMetadata.java - Aion Emulator Generator (Lost Academy Group)
// Headless Ghidra extraction script for Aion client binaries (Game.dll, Aion.bin, CrySystem.dll).
//@category LostAcademy.Aion

import ghidra.app.script.GhidraScript;
import ghidra.program.model.address.Address;
import ghidra.program.model.data.DataType;
import ghidra.program.model.data.Structure;
import ghidra.program.model.listing.Data;
import ghidra.program.model.listing.Function;
import ghidra.program.model.listing.FunctionIterator;
import ghidra.program.model.mem.MemoryBlock;
import ghidra.program.model.symbol.Reference;
import ghidra.program.model.symbol.ReferenceIterator;
import ghidra.program.model.symbol.Symbol;
import ghidra.program.model.symbol.SymbolIterator;
import ghidra.program.util.DefinedDataIterator;

import java.io.BufferedWriter;
import java.io.File;
import java.io.FileOutputStream;
import java.io.OutputStreamWriter;
import java.nio.charset.StandardCharsets;
import java.util.ArrayList;
import java.util.Iterator;
import java.util.List;

public class ExtractAionMetadata extends GhidraScript {

    private static String esc(String s) {
        if (s == null) return "";
        StringBuilder sb = new StringBuilder(s.length() + 16);
        for (int i = 0; i < s.length(); i++) {
            char c = s.charAt(i);
            switch (c) {
                case '"': sb.append("\\\""); break;
                case '\\': sb.append("\\\\"); break;
                case '\n': sb.append("\\n"); break;
                case '\r': sb.append("\\r"); break;
                case '\t': sb.append("\\t"); break;
                default:
                    if (c < 0x20) {
                        sb.append(String.format("\\u%04x", (int) c));
                    } else {
                        sb.append(c);
                    }
            }
        }
        return sb.toString();
    }

    @Override
    public void run() throws Exception {
        String[] args = getScriptArgs();
        if (args.length < 1) {
            printerr("Usage: ExtractAionMetadata.java <output_json_path>");
            return;
        }
        File outFile = new File(args[0]);
        if (outFile.getParentFile() != null) {
            outFile.getParentFile().mkdirs();
        }

        int maxFunctions = 2500;
        int maxSymbols = 2500;
        int maxStrings = 3000;
        int maxXrefs = 2000;
        int maxStructs = 500;

        StringBuilder json = new StringBuilder(262144);
        json.append("{\n");
        json.append("  \"program_name\": \"").append(esc(currentProgram.getName())).append("\",\n");
        json.append("  \"language_id\": \"").append(esc(currentProgram.getLanguageID().toString())).append("\",\n");
        json.append("  \"compiler_spec\": \"").append(esc(currentProgram.getCompilerSpec().getCompilerSpecID().toString())).append("\",\n");
        json.append("  \"image_base\": \"").append(esc(currentProgram.getImageBase().toString())).append("\",\n");

        // Functions
        json.append("  \"functions\": [\n");
        FunctionIterator fIter = currentProgram.getFunctionManager().getFunctions(true);
        int fCount = 0;
        int totalFunctions = 0;
        while (fIter.hasNext() && !monitor.isCancelled()) {
            Function fn = fIter.next();
            totalFunctions++;
            if (fCount < maxFunctions) {
                if (fCount > 0) json.append(",\n");
                long bodySize = fn.getBody() != null ? fn.getBody().getNumAddresses() : 0L;
                int paramCount = fn.getParameterCount();
                json.append("    {\"name\":\"").append(esc(fn.getName()))
                    .append("\",\"address\":\"").append(esc(fn.getEntryPoint().toString()))
                    .append("\",\"size\":").append(bodySize)
                    .append(",\"param_count\":").append(paramCount)
                    .append(",\"calling_convention\":\"").append(esc(fn.getCallingConventionName()))
                    .append("\"}");
                fCount++;
            }
        }
        json.append("\n  ],\n");
        json.append("  \"total_functions\": ").append(totalFunctions).append(",\n");

        // Symbols
        json.append("  \"symbols\": [\n");
        SymbolIterator sIter = currentProgram.getSymbolTable().getAllSymbols(true);
        int sCount = 0;
        int totalSymbols = 0;
        while (sIter.hasNext() && !monitor.isCancelled()) {
            Symbol sym = sIter.next();
            totalSymbols++;
            if (sCount < maxSymbols) {
                if (sCount > 0) json.append(",\n");
                json.append("    {\"name\":\"").append(esc(sym.getName()))
                    .append("\",\"address\":\"").append(esc(sym.getAddress().toString()))
                    .append("\",\"kind\":\"").append(esc(sym.getSymbolType().toString()))
                    .append("\",\"external\":").append(sym.isExternal())
                    .append("}");
                sCount++;
            }
        }
        json.append("\n  ],\n");
        json.append("  \"total_symbols\": ").append(totalSymbols).append(",\n");

        // Strings & protocol xrefs
        json.append("  \"strings\": [\n");
        List<String> xrefJson = new ArrayList<>();
        int strCount = 0;
        int totalStrings = 0;
        for (Data data : DefinedDataIterator.definedStrings(currentProgram)) {
            if (monitor.isCancelled()) break;
            Object val = data.getValue();
            if (val == null) continue;
            String text = val.toString();
            if (text.length() < 3) continue;
            totalStrings++;
            boolean protocolRelevant = text.startsWith("S_") || text.startsWith("C_")
                || text.contains("Packet") || text.contains("Opcode") || text.contains("aion");
            if (strCount < maxStrings && (protocolRelevant || strCount < 600)) {
                if (strCount > 0) json.append(",\n");
                json.append("    {\"address\":\"").append(esc(data.getAddress().toString()))
                    .append("\",\"value\":\"").append(esc(text.length() > 180 ? text.substring(0, 180) : text))
                    .append("\",\"protocol_relevant\":").append(protocolRelevant)
                    .append("}");
                strCount++;
            }
            if (protocolRelevant && xrefJson.size() < maxXrefs) {
                ReferenceIterator refs = currentProgram.getReferenceManager().getReferencesTo(data.getAddress());
                while (refs.hasNext() && xrefJson.size() < maxXrefs) {
                    Reference ref = refs.next();
                    Address from = ref.getFromAddress();
                    Function caller = currentProgram.getFunctionManager().getFunctionContaining(from);
                    String fnName = caller != null ? caller.getName() : "unknown";
                    xrefJson.add("    {\"from_address\":\"" + esc(from.toString())
                        + "\",\"to_address\":\"" + esc(data.getAddress().toString())
                        + "\",\"function\":\"" + esc(fnName)
                        + "\",\"symbol_or_string\":\"" + esc(text.length() > 100 ? text.substring(0, 100) : text)
                        + "\",\"ref_type\":\"" + esc(ref.getReferenceType().getName()) + "\"}");
                }
            }
        }
        json.append("\n  ],\n");
        json.append("  \"total_strings\": ").append(totalStrings).append(",\n");

        json.append("  \"xrefs\": [\n");
        for (int i = 0; i < xrefJson.size(); i++) {
            if (i > 0) json.append(",\n");
            json.append(xrefJson.get(i));
        }
        json.append("\n  ],\n");

        // Structures
        json.append("  \"structs\": [\n");
        Iterator<DataType> dtIter = currentProgram.getDataTypeManager().getAllDataTypes();
        int stCount = 0;
        while (dtIter.hasNext() && stCount < maxStructs && !monitor.isCancelled()) {
            DataType dt = dtIter.next();
            if (dt instanceof Structure) {
                Structure st = (Structure) dt;
                if (stCount > 0) json.append(",\n");
                json.append("    {\"name\":\"").append(esc(st.getName()))
                    .append("\",\"size\":").append(st.getLength())
                    .append(",\"field_count\":").append(st.getNumComponents())
                    .append("}");
                stCount++;
            }
        }
        json.append("\n  ]\n");
        json.append("}\n");

        try (BufferedWriter writer = new BufferedWriter(
                new OutputStreamWriter(new FileOutputStream(outFile), StandardCharsets.UTF_8))) {
            writer.write(json.toString());
        }
        println("ExtractAionMetadata completed: functions=" + totalFunctions + ", symbols=" + totalSymbols + ", strings=" + totalStrings);
    }
}
"#;
