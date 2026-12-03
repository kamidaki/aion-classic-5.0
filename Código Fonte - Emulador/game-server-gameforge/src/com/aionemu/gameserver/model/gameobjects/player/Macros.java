package com.aionemu.gameserver.model.gameobjects.player;

import java.util.ArrayList;
import java.util.HashMap;
import java.util.List;
import java.util.Map;

/**
 * @author Lost Academy Team & Durak
 */
public class Macros {

	/** Official Classic 5.0 macro_dialog.xml slot_num="12" and Game.dll 0x1808C08C0 max XML length 512 chars. */
	public static final int MAX_SLOTS = 12;
	public static final int MAX_XML_LENGTH = 512;

	private final Map<Integer, Macro> macrosById = new HashMap<>(MAX_SLOTS);

	public synchronized List<Macro> getAll() {
		return new ArrayList<>(macrosById.values());
	}

	/**
	 * @return <tt>true</tt> if given macro ID was not used before.
	 */
	public synchronized boolean add(int macroId, String macroXML) {
		if (macroId < 1 || macroId > MAX_SLOTS)
			throw new IllegalArgumentException("Invalid macro ID: " + macroId);
		if (macroXML == null)
			throw new IllegalArgumentException("Macro XML must not be null");
		String bounded = macroXML.length() > MAX_XML_LENGTH ? macroXML.substring(0, MAX_XML_LENGTH) : macroXML;
		return macrosById.put(macroId, new Macro(macroId, bounded)) == null;
	}

	public synchronized boolean remove(int macroId) {
		return macrosById.remove(macroId) != null;
	}

	public record Macro(int id, String xml) {}
}
