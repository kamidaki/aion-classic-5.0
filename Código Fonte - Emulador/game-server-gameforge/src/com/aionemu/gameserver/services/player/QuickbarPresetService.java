package com.aionemu.gameserver.services.player;

import java.io.ByteArrayOutputStream;
import java.nio.ByteBuffer;
import java.nio.ByteOrder;
import java.nio.charset.StandardCharsets;
import java.util.ArrayList;
import java.util.List;
import java.util.zip.Deflater;

import com.aionemu.gameserver.model.PlayerClass;
import com.aionemu.gameserver.model.Race;
import com.aionemu.gameserver.model.gameobjects.player.Player;

/**
 * Generates the canonical Aion Classic 5.0 initial Quickbar ({@code shortcuts}, {@code SM_UI_SETTINGS type=1})
 * matching {@code client_default_key.xml} and official GameForge Classic 5.0 captures:
 * <ul>
 *   <li>Class active/action skills in their official default slots (0-indexed).</li>
 *   <li>Starter {@code [Supply]} consumables in official slots 19..23 and 31:
 *       scroll (Courage 164000221 for attack-speed classes / Awakening 164000230 for casting classes),
 *       Raging Wind (164000227), Sprinting (164000224), Focus Agent (160003577), Rally Serum (160003578),
 *       and Major Recovery Potion (164000259).</li>
 *   <li>Exact binary wire framing: {@code [4B LE totalLen][4B LE uncompLen][zlib(0xCD 0x00 0x01 0x00 + UTF-16LE XML + 0x00 0x00)]}.</li>
 * </ul>
 * Only applied to brand-new characters whose {@code shortcuts} blob is null; never overwrites existing characters.
 *
 * @author Lost Academy Group
 */
public final class QuickbarPresetService {

	public static final int TYPE_ITEM = 1;
	public static final int TYPE_SKILL = 21;

	private static final int ACTION_EXECUTE = 50006;
	private static final int ACTION_GET_ITEM = 50002;
	private static final int ACTION_REST_MODE = 50001;
	private static final int SKILL_MENDING = 1804;
	private static final int SKILL_AROMATHERAPY = 1823;
	private static final int SKILL_RETURN = 1801;

	public static final int ITEM_COURAGE_SCROLL = 164000221;
	public static final int ITEM_AWAKENING_SCROLL = 164000230;
	public static final int ITEM_RAGING_WIND_SCROLL = 164000227;
	public static final int ITEM_SPRINTING_SCROLL = 164000224;
	public static final int ITEM_FOCUS_AGENT = 160003577;
	public static final int ITEM_RALLY_SERUM = 160003578;
	public static final int ITEM_RECOVERY_POTION = 164000259;

	public record QuickbarEntry(int slot, int type, int id) {
	}

	private QuickbarPresetService() {
	}

	public static boolean isCastingScrollClass(PlayerClass playerClass) {
		if (playerClass == null) {
			return false;
		}
		return switch (playerClass) {
			case SORCERER, SPIRIT_MASTER, CLERIC, MAGE, PRIEST, BARD, ARTIST -> true;
			default -> false;
		};
	}

	/**
	 * Returns the ordered canonical Classic 5.0 Quickbar entries (0-indexed slots) for the given class and race.
	 */
	public static List<QuickbarEntry> getDefaultEntries(PlayerClass playerClass, Race race) {
		List<QuickbarEntry> entries = new ArrayList<>(28);
		boolean asmo = race == Race.ASMODIANS;
		int speedScrollId = isCastingScrollClass(playerClass) ? ITEM_AWAKENING_SCROLL : ITEM_COURAGE_SCROLL;

		entries.add(new QuickbarEntry(0, TYPE_SKILL, ACTION_EXECUTE));

		if (playerClass != null) {
			switch (playerClass) {
				case GLADIATOR, WARRIOR -> {
					addSkills(entries, new int[][] {
						{ 1, 351 }, { 2, 291 }, { 3, 400 }, { 4, 2264 }, { 5, 182 },
						{ 12, 169 }, { 13, 151 }, { 14, 284 }, { 15, 158 }
					});
					addCommonConsumablesAndRest(entries, speedScrollId);
					entries.add(new QuickbarEntry(26, TYPE_SKILL, 348));
					addCommonTail(entries);
					return entries;
				}
				case TEMPLAR -> {
					addSkills(entries, new int[][] {
						{ 1, 2691 }, { 2, 3790 }, { 3, 519 }, { 4, 410 }, { 5, 182 },
						{ 12, 169 }, { 13, 151 }, { 14, 441 }, { 15, 158 }, { 16, 173 }
					});
					addCommonConsumablesAndRest(entries, speedScrollId);
					addSkills(entries, new int[][] { { 26, 500 }, { 27, 520 } });
					addCommonTail(entries);
					return entries;
				}
				case ASSASSIN, SCOUT -> {
					addSkills(entries, new int[][] {
						{ 1, 564 }, { 2, 551 }, { 3, 935 }, { 4, 803 }, { 5, 582 },
						{ 12, 816 }, { 13, 815 }, { 14, 839 }, { 15, 572 }, { 16, 3944 }
					});
					addCommonConsumablesAndRest(entries, speedScrollId);
					addSkills(entries, new int[][] { { 26, 908 }, { 27, 905 } });
					addCommonTail(entries);
					return entries;
				}
				case RANGER -> {
					addSkills(entries, new int[][] {
						{ 1, 2559 }, { 2, 678 }, { 3, 704 }, { 4, 651 }, { 5, 3779 },
						{ 12, 674 }, { 13, 786 }, { 14, 577 }, { 15, 572 }, { 16, 559 }
					});
					addCommonConsumablesAndRest(entries, speedScrollId);
					addSkills(entries, new int[][] { { 26, 780 }, { 27, 789 } });
					addCommonTail(entries);
					return entries;
				}
				case SORCERER, MAGE -> {
					addSkills(entries, new int[][] {
						{ 1, 1351 }, { 2, 1567 }, { 3, 1594 }, { 4, 1588 }, { 5, 1463 },
						{ 12, 1373 }, { 13, 1362 }, { 14, 1358 }, { 15, 1495 }, { 16, 2289 }
					});
					addCommonConsumablesAndRest(entries, speedScrollId);
					addSkills(entries, new int[][] { { 26, asmo ? 1382 : 1381 }, { 27, 1370 }, { 28, 1377 } });
					addCommonTail(entries);
					return entries;
				}
				case SPIRIT_MASTER -> {
					addSkills(entries, new int[][] {
						{ 1, 2295 }, { 2, 1772 }, { 3, 3802 }, { 4, 1661 }, { 5, 1651 },
						{ 12, 1373 }, { 13, 1351 }, { 14, 1362 }, { 15, 1358 }, { 16, 1770 }
					});
					addCommonConsumablesAndRest(entries, speedScrollId);
					addSkills(entries, new int[][] { { 26, 1760 }, { 27, 1370 }, { 28, 1377 }, { 29, 1606 } });
					addCommonTail(entries);
					return entries;
				}
				case CLERIC, PRIEST -> {
					addSkills(entries, new int[][] {
						{ 1, 1178 }, { 2, 3807 }, { 3, 1071 }, { 4, 1170 }, { 5, 3784 },
						{ 12, 951 }, { 13, 955 }, { 14, 1099 }, { 15, 975 }, { 16, 962 }, { 17, 965 }
					});
					addCommonConsumablesAndRest(entries, speedScrollId);
					addSkills(entries, new int[][] { { 26, 1166 }, { 27, 972 }, { 28, 969 }, { 29, 1095 } });
					addCommonTail(entries);
					return entries;
				}
				case CHANTER -> {
					addSkills(entries, new int[][] {
						{ 1, 1334 }, { 2, 3812 }, { 3, 2000 }, { 4, 1214 }, { 5, 3785 }, { 6, 1207 },
						{ 12, 951 }, { 13, 955 }, { 14, 962 }, { 15, 1249 }, { 16, 975 }, { 17, 1326 }
					});
					addCommonConsumablesAndRest(entries, speedScrollId);
					addSkills(entries, new int[][] { { 26, 1304 }, { 27, 972 }, { 28, 969 }, { 29, 965 }, { 30, 958 } });
					addCommonTail(entries);
					return entries;
				}
				case REVENANT, THUNDERER, MONK -> {
					addSkills(entries, new int[][] {
						{ 1, 2506 }, { 2, 2390 }, { 3, 2455 }, { 4, 2514 }, { 5, 2428 },
						{ 12, 2436 }, { 13, 2492 }, { 14, 2509 }, { 15, 2478 }
					});
					addCommonConsumablesAndRest(entries, speedScrollId);
					entries.add(new QuickbarEntry(26, TYPE_SKILL, 2484));
					addCommonTail(entries);
					return entries;
				}
				case BRAWLER, STRIKER -> {
					addSkills(entries, new int[][] {
						{ 1, 2831 }, { 2, 2768 }, { 3, 2970 }, { 4, 2906 },
						{ 12, 2775 }, { 13, 2943 }
					});
					addCommonConsumablesAndRest(entries, speedScrollId);
					addCommonTail(entries);
					return entries;
				}
				case LUMINESS, ORCHESTRATOR -> {
					addSkills(entries, new int[][] {
						{ 1, 3221 }, { 2, 3408 }, { 3, 3329 }, { 4, 3390 }, { 5, 3213 },
						{ 12, 3426 }, { 13, 3369 }, { 14, 3370 }, { 15, 3227 }, { 16, 3233 }
					});
					addCommonConsumablesAndRest(entries, speedScrollId);
					addSkills(entries, new int[][] { { 26, 3299 }, { 27, 3311 }, { 28, 3239 }, { 29, 3245 } });
					addCommonTail(entries);
					return entries;
				}
				case PHOENIX, GUNNER, ENGINEER -> {
					addSkills(entries, new int[][] {
						{ 1, 4031 }, { 2, 4177 }, { 3, 4149 }, { 4, 4160 }, { 5, 4184 },
						{ 12, 4123 }, { 13, 4110 }, { 14, 4017 }, { 15, 4062 }
					});
					addCommonConsumablesAndRest(entries, speedScrollId);
					entries.add(new QuickbarEntry(26, TYPE_SKILL, 4053));
					addCommonTail(entries);
					return entries;
				}
				case SOUL_REAPER, REAPER -> {
					addSkills(entries, new int[][] {
						{ 1, 4404 }, { 2, 4424 }, { 3, 4409 }, { 4, 4419 }, { 5, 4431 },
						{ 12, 4414 }, { 13, 4430 }, { 14, 4427 }
					});
					addCommonConsumablesAndRest(entries, speedScrollId);
					addCommonTail(entries);
					return entries;
				}
				case BARD, ARTIST -> {
					entries.add(new QuickbarEntry(1, TYPE_SKILL, 22203));
					addCommonConsumablesAndRest(entries, speedScrollId);
					addCommonTail(entries);
					return entries;
				}
				default -> {
				}
			}
		}

		addCommonConsumablesAndRest(entries, speedScrollId);
		addCommonTail(entries);
		return entries;
	}

	private static void addSkills(List<QuickbarEntry> entries, int[][] slotSkillPairs) {
		for (int[] pair : slotSkillPairs) {
			entries.add(new QuickbarEntry(pair[0], TYPE_SKILL, pair[1]));
		}
	}

	private static void addCommonConsumablesAndRest(List<QuickbarEntry> entries, int speedScrollId) {
		entries.add(new QuickbarEntry(19, TYPE_ITEM, speedScrollId));
		entries.add(new QuickbarEntry(20, TYPE_ITEM, ITEM_RAGING_WIND_SCROLL));
		entries.add(new QuickbarEntry(21, TYPE_ITEM, ITEM_SPRINTING_SCROLL));
		entries.add(new QuickbarEntry(22, TYPE_ITEM, ITEM_FOCUS_AGENT));
		entries.add(new QuickbarEntry(23, TYPE_ITEM, ITEM_RALLY_SERUM));
		entries.add(new QuickbarEntry(24, TYPE_SKILL, SKILL_MENDING));
		entries.add(new QuickbarEntry(25, TYPE_SKILL, SKILL_AROMATHERAPY));
	}

	private static void addCommonTail(List<QuickbarEntry> entries) {
		entries.add(new QuickbarEntry(31, TYPE_ITEM, ITEM_RECOVERY_POTION));
		entries.add(new QuickbarEntry(32, TYPE_SKILL, ACTION_GET_ITEM));
		entries.add(new QuickbarEntry(33, TYPE_SKILL, ACTION_REST_MODE));
		entries.add(new QuickbarEntry(35, TYPE_SKILL, SKILL_RETURN));
	}

	public static String buildXml(PlayerClass playerClass, Race race) {
		List<QuickbarEntry> entries = getDefaultEntries(playerClass, race);
		StringBuilder sb = new StringBuilder(1024);
		sb.append("<?xml version=\"1.0\" encoding=\"UTF-16\"?>\r\n");
		sb.append("<options>\r\n");
		sb.append("<chainskill>6500000000000000</chainskill>\r\n");
		sb.append("<quickbar_autouse></quickbar_autouse>\r\n");
		sb.append("<quickbar_option_ex>\r\n");
		for (QuickbarEntry entry : entries) {
			sb.append("<qb>").append(entry.slot()).append(' ').append(entry.type()).append(' ').append(entry.id()).append("</qb>");
		}
		sb.append("\r\n\r\n</quickbar_option_ex>\r\n");
		sb.append("</options>\r\n");
		return sb.toString();
	}

	/**
	 * Builds the exact Classic 5.0 {@code shortcuts} blob ({@code [4B totalLen][4B uncompLen][zlib]}),
	 * matching official {@code C_UI_SETTINGS (0x1A)} / {@code S_UI_SETTINGS (0x1E)} type 1 framing.
	 */
	public static byte[] buildShortcutsBlob(PlayerClass playerClass, Race race) {
		byte[] xmlBytes = buildXml(playerClass, race).getBytes(StandardCharsets.UTF_16LE);
		byte[] uncomp = new byte[4 + xmlBytes.length + 2];
		// Official Classic 5.0 header observed in all S_UI_SETTINGS(1) captures: CD 00 01 00
		uncomp[0] = (byte) 0xCD;
		uncomp[1] = 0x00;
		uncomp[2] = 0x01;
		uncomp[3] = 0x00;
		System.arraycopy(xmlBytes, 0, uncomp, 4, xmlBytes.length);
		// Final 2 bytes remain 0x00, 0x00 (UTF-16LE null terminator)

		Deflater deflater = new Deflater(Deflater.DEFAULT_COMPRESSION);
		deflater.setInput(uncomp);
		deflater.finish();
		ByteArrayOutputStream compressed = new ByteArrayOutputStream(uncomp.length);
		byte[] buf = new byte[512];
		while (!deflater.finished()) {
			int n = deflater.deflate(buf);
			if (n > 0) {
				compressed.write(buf, 0, n);
			}
		}
		deflater.end();

		byte[] zBytes = compressed.toByteArray();
		int totalLen = 8 + zBytes.length;
		ByteBuffer out = ByteBuffer.allocate(totalLen).order(ByteOrder.LITTLE_ENDIAN);
		out.putInt(totalLen);
		out.putInt(uncomp.length);
		out.put(zBytes);
		return out.array();
	}

	/**
	 * Initializes the default Quickbar on a newly created player if and only if no shortcuts exist yet.
	 */
	public static boolean initializeNewPlayerQuickbar(Player player) {
		if (player == null || player.getPlayerSettings() == null) {
			return false;
		}
		if (player.getPlayerSettings().getShortcuts() != null && player.getPlayerSettings().getShortcuts().length > 0) {
			return false;
		}
		byte[] blob = buildShortcutsBlob(player.getPlayerClass(), player.getRace());
		player.getPlayerSettings().setShortcuts(blob);
		return true;
	}
}
