// @category AionKnowledgeBase
// Export evidence for one address from an already analyzed Ghidra Program.
import ghidra.app.decompiler.DecompInterface;
import ghidra.app.decompiler.DecompileResults;
import ghidra.app.script.GhidraScript;
import ghidra.program.model.address.Address;
import ghidra.program.model.listing.Function;
import ghidra.program.model.listing.Instruction;
import ghidra.program.model.listing.InstructionIterator;
import ghidra.program.model.symbol.Reference;
import ghidra.program.model.symbol.ReferenceIterator;
import java.io.File;
import java.io.OutputStreamWriter;
import java.nio.charset.StandardCharsets;
import java.nio.file.Files;
import java.nio.file.Path;
import java.nio.file.StandardCopyOption;
import java.util.Arrays;
import java.util.HashSet;
import java.util.Set;

public class ExportFunctionEvidence extends GhidraScript {
    private static String quote(String value) {
        if (value == null) value = "";
        StringBuilder out = new StringBuilder(value.length() + 2);
        out.append('"');
        for (int i = 0; i < value.length(); i++) {
            char c = value.charAt(i);
            switch (c) {
                case '"': out.append("\\\""); break;
                case '\\': out.append("\\\\"); break;
                case '\n': out.append("\\n"); break;
                case '\r': out.append("\\r"); break;
                case '\t': out.append("\\t"); break;
                default:
                    if (c < 0x20) out.append(String.format("\\u%04x", (int)c));
                    else out.append(c);
            }
        }
        return out.append('"').toString();
    }

    private static String address(Address address) {
        return address == null ? "" : address.toString();
    }

    private static void field(StringBuilder json, String key, String value, boolean comma) {
        json.append("  ").append(quote(key)).append(": ").append(quote(value));
        if (comma) json.append(',');
        json.append('\n');
    }

    @Override
    protected void run() throws Exception {
        String[] args = getScriptArgs();
        if (args.length < 3) throw new IllegalArgumentException("Expected: <entry-address> <binary-sha256> <output-json>");
        Set<String> fields = new HashSet<>();
        if (args.length > 3) {
            for (int i = 3; i < args.length; i++) fields.addAll(Arrays.asList(args[i].split(",")));
        } else {
            fields.addAll(Arrays.asList("pseudocode", "assembly", "incoming_references", "outgoing_references"));
        }
        Address requested = toAddr(args[0]);
        String binarySha256 = args[1];
        Path destination = new File(args[2]).toPath().toAbsolutePath();
        StringBuilder json = new StringBuilder(65536);
        json.append("{\n  \"schema_version\": 1,\n  \"operation\": \"analyze_function\",\n");
        field(json, "program_name", currentProgram.getName(), true);
        field(json, "language_id", currentProgram.getLanguageID().toString(), true);
        field(json, "compiler_spec", currentProgram.getCompilerSpec().getCompilerSpecID().toString(), true);
        field(json, "binary_sha256", binarySha256, true);
        field(json, "requested_address", address(requested), true);
        field(json, "requested_fields", String.join(",", fields), true);

        Function function = currentProgram.getFunctionManager().getFunctionAt(requested);
        if (function == null) function = currentProgram.getFunctionManager().getFunctionContaining(requested);
        json.append("  \"function_found\": ").append(function != null).append(",\n");
        if (function == null) {
            field(json, "error", "No function contains the requested address in the saved program.", false);
            json.append("}\n");
            writeResult(destination, json.toString());
            return;
        }

        field(json, "name", function.getName(), true);
        field(json, "entry_address", address(function.getEntryPoint()), true);
        field(json, "signature", function.getPrototypeString(false, false), true);
        json.append("  \"body_bytes\": ").append(function.getBody().getNumAddresses()).append(",\n");
        json.append("  \"is_thunk\": ").append(function.isThunk()).append(",\n");
        json.append("  \"is_external\": ").append(function.isExternal()).append(",\n");

        String pseudocode = "";
        String decompileError = "";
        if (fields.contains("pseudocode")) {
            DecompInterface decompiler = new DecompInterface();
            decompiler.openProgram(currentProgram);
            DecompileResults decompiled = decompiler.decompileFunction(function, 90, monitor);
            pseudocode = decompiled.decompileCompleted() && decompiled.getDecompiledFunction() != null
                ? decompiled.getDecompiledFunction().getC() : "";
            decompileError = decompiled.getErrorMessage() == null ? "" : decompiled.getErrorMessage();
            decompiler.dispose();
        }
        field(json, "pseudocode", pseudocode, true);
        field(json, "decompile_error", decompileError, true);

        json.append("  \"incoming_references\": [\n");
        ReferenceIterator incoming = fields.contains("incoming_references")
            ? currentProgram.getReferenceManager().getReferencesTo(function.getEntryPoint()) : null;
        int inCount = 0;
        while (incoming != null && incoming.hasNext() && inCount < 2000) {
            Reference ref = incoming.next();
            if (inCount++ > 0) json.append(",\n");
            json.append("    {\"from\":").append(quote(address(ref.getFromAddress())))
                .append(",\"to\":").append(quote(address(ref.getToAddress())))
                .append(",\"type\":").append(quote(ref.getReferenceType().toString())).append('}');
        }
        json.append("\n  ],\n  \"incoming_references_truncated\": ").append(incoming != null && incoming.hasNext()).append(",\n");

        json.append("  \"instructions\": [\n");
        InstructionIterator instructions = fields.contains("assembly")
            ? currentProgram.getListing().getInstructions(function.getBody(), true) : null;
        int instructionCount = 0;
        boolean instructionTruncated = false;
        while (instructions != null && instructions.hasNext()) {
            Instruction instruction = instructions.next();
            if (instructionCount >= 4000) { instructionTruncated = true; break; }
            if (instructionCount++ > 0) json.append(",\n");
            json.append("    {\"address\":").append(quote(address(instruction.getAddress())))
                .append(",\"mnemonic\":").append(quote(instruction.getMnemonicString()))
                .append(",\"text\":").append(quote(instruction.toString())).append('}');
        }
        json.append("\n  ],\n  \"instructions_truncated\": ").append(instructionTruncated).append(",\n");

        json.append("  \"outgoing_references\": [\n");
        int outCount = 0;
        boolean outgoingTruncated = false;
        if (fields.contains("outgoing_references")) {
            instructions = currentProgram.getListing().getInstructions(function.getBody(), true);
            while (instructions.hasNext()) {
                Instruction instruction = instructions.next();
                for (Reference ref : instruction.getReferencesFrom()) {
                    if (outCount >= 2000) { outgoingTruncated = true; break; }
                    if (outCount++ > 0) json.append(",\n");
                    json.append("    {\"from\":").append(quote(address(ref.getFromAddress())))
                        .append(",\"to\":").append(quote(address(ref.getToAddress())))
                        .append(",\"type\":").append(quote(ref.getReferenceType().toString())).append('}');
                }
                if (outgoingTruncated) break;
            }
        }
        json.append("\n  ],\n  \"outgoing_references_truncated\": ").append(outgoingTruncated).append('\n');
        json.append("}\n");
        writeResult(destination, json.toString());
    }

    private void writeResult(Path destination, String content) throws Exception {
        Files.createDirectories(destination.getParent());
        Path temporary = destination.resolveSibling(destination.getFileName().toString() + ".tmp");
        try (OutputStreamWriter writer = new OutputStreamWriter(Files.newOutputStream(temporary), StandardCharsets.UTF_8)) {
            writer.write(content);
        }
        Files.move(temporary, destination, StandardCopyOption.REPLACE_EXISTING, StandardCopyOption.ATOMIC_MOVE);
    }
}
