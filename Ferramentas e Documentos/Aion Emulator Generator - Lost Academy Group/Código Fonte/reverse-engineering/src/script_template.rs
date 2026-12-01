/// Ghidra Headless Java post-analysis script (v2) deployed into `Produto Compilado/ghidra/scripts/`.
/// Extracts functions, symbols, strings, protocol xrefs, struct field layouts, function call graphs,
/// bounded `DecompInterface` C pseudocode snippets, and native packet flow candidates as JSON.
pub const EXTRACT_AION_METADATA_JAVA: &str = r#"// ExtractAionMetadata.java (v2) - Aion Emulator Generator (Lost Academy Group)
// Deep Headless Ghidra extraction script: DecompInterface + Call Graphs + Struct Fields + Packet Flows.
//@category LostAcademy.Aion

import ghidra.app.decompiler.DecompInterface;
import ghidra.app.decompiler.DecompileResults;
import ghidra.app.script.GhidraScript;
import ghidra.program.model.address.Address;
import ghidra.program.model.data.DataType;
import ghidra.program.model.data.DataTypeComponent;
import ghidra.program.model.data.Structure;
import ghidra.program.model.listing.Data;
import ghidra.program.model.listing.DataIterator;
import ghidra.program.model.listing.Function;
import ghidra.program.model.listing.FunctionIterator;
import ghidra.program.model.symbol.Reference;
import ghidra.program.model.symbol.ReferenceIterator;
import ghidra.program.model.symbol.Symbol;
import ghidra.program.model.symbol.SymbolIterator;

import java.io.BufferedWriter;
import java.io.File;
import java.io.FileOutputStream;
import java.io.OutputStreamWriter;
import java.nio.charset.StandardCharsets;
import java.util.ArrayList;
import java.util.LinkedHashMap;
import java.util.LinkedHashSet;
import java.util.Iterator;
import java.util.List;
import java.util.Map;
import java.util.Set;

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

    private static String trunc(String s, int maxLen) {
        if (s == null) return "";
        return s.length() > maxLen ? s.substring(0, maxLen) : s;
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

        final int MAX_FUNCTIONS = 2500;
        final int MAX_SYMBOLS = 2500;
        final int MAX_STRINGS = 3000;
        final int MAX_XREFS = 2000;
        final int MAX_STRUCTS = 400;
        final int MAX_CALL_EDGES = 2000;
        final int MAX_DECOMPILE_FUNCTIONS = 80;
        final int PER_FN_DECOMPILE_TIMEOUT_SEC = 10;
        final int MAX_PSEUDOCODE_CHARS = 4096;
        final long GLOBAL_DECOMPILE_BUDGET_MS = 90000L;

        StringBuilder json = new StringBuilder(524288);
        json.append("{\n");
        json.append("  \"schema_version\": 2,\n");
        json.append("  \"program_name\": \"").append(esc(currentProgram.getName())).append("\",\n");
        json.append("  \"language_id\": \"").append(esc(currentProgram.getLanguageID().toString())).append("\",\n");
        json.append("  \"compiler_spec\": \"").append(esc(currentProgram.getCompilerSpec().getCompilerSpecID().toString())).append("\",\n");
        json.append("  \"image_base\": \"").append(esc(currentProgram.getImageBase().toString())).append("\",\n");

        // 1. Functions + export priority queue
        json.append("  \"functions\": [\n");
        FunctionIterator fIter = currentProgram.getFunctionManager().getFunctions(true);
        int fCount = 0;
        int totalFunctions = 0;
        List<Function> exportedOrNamedFns = new ArrayList<>();
        while (fIter.hasNext() && !monitor.isCancelled()) {
            Function fn = fIter.next();
            totalFunctions++;
            if (!fn.isThunk() && !fn.isExternal() && exportedOrNamedFns.size() < MAX_DECOMPILE_FUNCTIONS * 2) {
                String nm = fn.getName();
                if (!nm.startsWith("FUN_") || fn.getSymbol().isExternalEntryPoint()) {
                    exportedOrNamedFns.add(fn);
                }
            }
            if (fCount < MAX_FUNCTIONS) {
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

        // 2. Symbols
        json.append("  \"symbols\": [\n");
        SymbolIterator sIter = currentProgram.getSymbolTable().getAllSymbols(true);
        int sCount = 0;
        int totalSymbols = 0;
        while (sIter.hasNext() && !monitor.isCancelled()) {
            Symbol sym = sIter.next();
            totalSymbols++;
            if (sCount < MAX_SYMBOLS) {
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

        // 3. Strings & protocol xrefs + prioritize functions referencing protocol strings
        json.append("  \"strings\": [\n");
        List<String> xrefJson = new ArrayList<>();
        Map<Address, Function> priorityDecompileMap = new LinkedHashMap<>();
        Map<Address, List<String>> fnStringsMap = new LinkedHashMap<>();
        int strCount = 0;
        int totalStrings = 0;
        DataIterator dIter = currentProgram.getListing().getDefinedData(true);
        while (dIter.hasNext() && !monitor.isCancelled()) {
            Data data = dIter.next();
            if (!data.hasStringValue()) continue;
            Object val = data.getValue();
            if (val == null) continue;
            String text = val.toString();
            if (text.length() < 3) continue;
            totalStrings++;
            boolean protocolRelevant = text.startsWith("S_") || text.startsWith("C_")
                || text.contains("Packet") || text.contains("Opcode") || text.contains("aion")
                || text.contains("Send") || text.contains("Recv")
                || text.contains("QUEST_ID_") || text.contains("Quest") || text.contains("Instance")
                || text.contains("Dialog") || text.contains("Teleport") || text.contains("Windstream");
            if (strCount < MAX_STRINGS && (protocolRelevant || strCount < 600)) {
                if (strCount > 0) json.append(",\n");
                json.append("    {\"address\":\"").append(esc(data.getAddress().toString()))
                    .append("\",\"value\":\"").append(esc(trunc(text, 180)))
                    .append("\",\"protocol_relevant\":").append(protocolRelevant)
                    .append("}");
                strCount++;
            }
            if (protocolRelevant && xrefJson.size() < MAX_XREFS) {
                ReferenceIterator refs = currentProgram.getReferenceManager().getReferencesTo(data.getAddress());
                while (refs.hasNext() && xrefJson.size() < MAX_XREFS) {
                    Reference ref = refs.next();
                    Address from = ref.getFromAddress();
                    Function caller = currentProgram.getFunctionManager().getFunctionContaining(from);
                    String fnName = caller != null ? caller.getName() : "unknown";
                    if (caller != null && !caller.isExternal() && priorityDecompileMap.size() < MAX_DECOMPILE_FUNCTIONS) {
                        priorityDecompileMap.put(caller.getEntryPoint(), caller);
                        fnStringsMap.computeIfAbsent(caller.getEntryPoint(), k -> new ArrayList<>()).add(trunc(text, 80));
                    }
                    xrefJson.add("    {\"from_address\":\"" + esc(from.toString())
                        + "\",\"to_address\":\"" + esc(data.getAddress().toString())
                        + "\",\"function\":\"" + esc(fnName)
                        + "\",\"symbol_or_string\":\"" + esc(trunc(text, 100))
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

        // 4. Structures with full field layouts
        json.append("  \"structs\": [\n");
        Iterator<DataType> dtIter = currentProgram.getDataTypeManager().getAllDataTypes();
        int stCount = 0;
        while (dtIter.hasNext() && stCount < MAX_STRUCTS && !monitor.isCancelled()) {
            DataType dt = dtIter.next();
            if (dt instanceof Structure) {
                Structure st = (Structure) dt;
                if (stCount > 0) json.append(",\n");
                json.append("    {\"name\":\"").append(esc(st.getName()))
                    .append("\",\"size\":").append(st.getLength())
                    .append(",\"field_count\":").append(st.getNumComponents())
                    .append(",\"fields\":[");
                DataTypeComponent[] comps = st.getDefinedComponents();
                int fcLimit = Math.min(comps.length, 40);
                for (int c = 0; c < fcLimit; c++) {
                    if (c > 0) json.append(",");
                    DataTypeComponent comp = comps[c];
                    String fnm = comp.getFieldName() != null ? comp.getFieldName() : ("field_0x" + Integer.toHexString(comp.getOffset()));
                    json.append("{\"name\":\"").append(esc(fnm))
                        .append("\",\"offset\":").append(comp.getOffset())
                        .append(",\"data_type\":\"").append(esc(comp.getDataType().getDisplayName()))
                        .append("\",\"length\":").append(comp.getLength()).append("}");
                }
                json.append("]}");
                stCount++;
            }
        }
        json.append("\n  ],\n");

        // Fill remaining decompile slots with exported/named functions
        for (Function fn : exportedOrNamedFns) {
            if (priorityDecompileMap.size() >= MAX_DECOMPILE_FUNCTIONS) break;
            priorityDecompileMap.putIfAbsent(fn.getEntryPoint(), fn);
        }
        // Fallback: if still empty, sample first non-thunk functions
        if (priorityDecompileMap.isEmpty()) {
            FunctionIterator fIter2 = currentProgram.getFunctionManager().getFunctions(true);
            while (fIter2.hasNext() && priorityDecompileMap.size() < 25) {
                Function fn = fIter2.next();
                if (!fn.isThunk() && !fn.isExternal()) {
                    priorityDecompileMap.putIfAbsent(fn.getEntryPoint(), fn);
                }
            }
        }

        // 5. Call Graph Edges & Bounded DecompInterface Pseudocode
        List<String> callEdgesJson = new ArrayList<>();
        List<String> decompiledJson = new ArrayList<>();
        List<String> packetFlowsJson = new ArrayList<>();

        DecompInterface decomp = new DecompInterface();
        try {
            decomp.openProgram(currentProgram);
            long decompileStart = System.currentTimeMillis();

            for (Function fn : priorityDecompileMap.values()) {
                if (monitor.isCancelled()) break;

                List<String> callersList = new ArrayList<>();
                List<String> calleesList = new ArrayList<>();
                Set<Function> callingFns = fn.getCallingFunctions(monitor);
                for (Function cfn : callingFns) {
                    if (callersList.size() < 20) callersList.add(cfn.getName());
                    if (callEdgesJson.size() < MAX_CALL_EDGES) {
                        callEdgesJson.add("    {\"caller\":\"" + esc(cfn.getName())
                            + "\",\"caller_address\":\"" + esc(cfn.getEntryPoint().toString())
                            + "\",\"callee\":\"" + esc(fn.getName())
                            + "\",\"callee_address\":\"" + esc(fn.getEntryPoint().toString()) + "\"}");
                    }
                }
                Set<Function> calledFns = fn.getCalledFunctions(monitor);
                for (Function cfn : calledFns) {
                    if (calleesList.size() < 25) calleesList.add(cfn.getName());
                    if (callEdgesJson.size() < MAX_CALL_EDGES) {
                        callEdgesJson.add("    {\"caller\":\"" + esc(fn.getName())
                            + "\",\"caller_address\":\"" + esc(fn.getEntryPoint().toString())
                            + "\",\"callee\":\"" + esc(cfn.getName())
                            + "\",\"callee_address\":\"" + esc(cfn.getEntryPoint().toString()) + "\"}");
                    }
                }

                String cCode = "";
                if ((System.currentTimeMillis() - decompileStart) < GLOBAL_DECOMPILE_BUDGET_MS) {
                    DecompileResults res = decomp.decompileFunction(fn, PER_FN_DECOMPILE_TIMEOUT_SEC, monitor);
                    if (res != null && res.decompileCompleted() && res.getDecompiledFunction() != null) {
                        cCode = trunc(res.getDecompiledFunction().getC(), MAX_PSEUDOCODE_CHARS);
                    }
                }

                List<String> refStrs = fnStringsMap.getOrDefault(fn.getEntryPoint(), new ArrayList<>());
                StringBuilder entry = new StringBuilder();
                entry.append("    {\"name\":\"").append(esc(fn.getName()))
                    .append("\",\"address\":\"").append(esc(fn.getEntryPoint().toString()))
                    .append("\",\"signature\":\"").append(esc(fn.getPrototypeString(false, false)))
                    .append("\",\"c_pseudocode\":\"").append(esc(cCode))
                    .append("\",\"callers\":[");
                for (int i = 0; i < callersList.size(); i++) {
                    if (i > 0) entry.append(",");
                    entry.append("\"").append(esc(callersList.get(i))).append("\"");
                }
                entry.append("],\"callees\":[");
                for (int i = 0; i < calleesList.size(); i++) {
                    if (i > 0) entry.append(",");
                    entry.append("\"").append(esc(calleesList.get(i))).append("\"");
                }
                entry.append("],\"referenced_strings\":[");
                int rLim = Math.min(refStrs.size(), 12);
                for (int i = 0; i < rLim; i++) {
                    if (i > 0) entry.append(",");
                    entry.append("\"").append(esc(refStrs.get(i))).append("\"");
                }
                entry.append("]}");
                decompiledJson.add(entry.toString());

                // Emit packet flow record for every C_* / S_* string referenced by this function
                for (String rs : refStrs) {
                    if ((rs.startsWith("C_") || rs.startsWith("S_")) && packetFlowsJson.size() < 200) {
                        StringBuilder pf = new StringBuilder();
                        pf.append("    {\"packet_symbol\":\"").append(esc(rs))
                            .append("\",\"handler_function\":\"").append(esc(fn.getName()))
                            .append("\",\"handler_address\":\"").append(esc(fn.getEntryPoint().toString()))
                            .append("\",\"c_pseudocode\":\"").append(esc(trunc(cCode, 2048)))
                            .append("\",\"callers\":[");
                        for (int i = 0; i < callersList.size(); i++) {
                            if (i > 0) pf.append(",");
                            pf.append("\"").append(esc(callersList.get(i))).append("\"");
                        }
                        pf.append("],\"callees\":[");
                        for (int i = 0; i < calleesList.size(); i++) {
                            if (i > 0) pf.append(",");
                            pf.append("\"").append(esc(calleesList.get(i))).append("\"");
                        }
                        pf.append("]}");
                        packetFlowsJson.add(pf.toString());
                    }
                }
            }
        } finally {
            decomp.dispose();
        }

        json.append("  \"call_edges\": [\n");
        for (int i = 0; i < callEdgesJson.size(); i++) {
            if (i > 0) json.append(",\n");
            json.append(callEdgesJson.get(i));
        }
        json.append("\n  ],\n");

        json.append("  \"decompiled_functions\": [\n");
        for (int i = 0; i < decompiledJson.size(); i++) {
            if (i > 0) json.append(",\n");
            json.append(decompiledJson.get(i));
        }
        json.append("\n  ],\n");

        json.append("  \"packet_flows\": [\n");
        for (int i = 0; i < packetFlowsJson.size(); i++) {
            if (i > 0) json.append(",\n");
            json.append(packetFlowsJson.get(i));
        }
        json.append("\n  ]\n");
        json.append("}\n");

        try (BufferedWriter writer = new BufferedWriter(
                new OutputStreamWriter(new FileOutputStream(outFile), StandardCharsets.UTF_8))) {
            writer.write(json.toString());
        }
        println("ExtractAionMetadata v2 completed: functions=" + totalFunctions
            + ", symbols=" + totalSymbols
            + ", strings=" + totalStrings
            + ", decompiled=" + decompiledJson.size()
            + ", call_edges=" + callEdgesJson.size()
            + ", packet_flows=" + packetFlowsJson.size());
    }
}
"#;
