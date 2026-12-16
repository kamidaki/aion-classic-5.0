package com.aionemu.gameserver.services.l10n;

import com.aionemu.gameserver.model.gameobjects.player.Player;
import com.aionemu.gameserver.model.templates.TitleTemplate;
import com.aionemu.gameserver.model.templates.VisibleObjectTemplate;
import com.aionemu.gameserver.model.templates.world.WorldMapTemplate;

/**
 * Bidirectional ENG / BRA localization helper.
 * <ul>
 *   <li>ENG client (-lang:ENG / \l10n\ENG\) -> strictly uses {@code name_en} and English strings.</li>
 *   <li>BRA client (-lang:BRA / \l10n\BRA\) -> strictly uses {@code name_pt} and Portuguese strings.</li>
 * </ul>
 *
 * @author Lost Academy Group
 */
public final class ClientL10n {

	private ClientL10n() {
	}

	public static boolean isEnglish(Player player) {
		return player == null || player.isEnglishClient();
	}

	public static String pick(Player player, String en, String pt) {
		return isEnglish(player) ? en : pt;
	}

	public static String pick(boolean english, String en, String pt) {
		return english ? en : pt;
	}

	public static String name(Player player, VisibleObjectTemplate template) {
		return template == null ? "" : template.getName(isEnglish(player));
	}

	public static String name(boolean english, VisibleObjectTemplate template) {
		return template == null ? "" : template.getName(english);
	}

	public static String title(Player player, TitleTemplate template) {
		return template == null ? "" : template.getName(isEnglish(player));
	}

	public static String mapName(Player player, WorldMapTemplate template) {
		return template == null ? "" : template.getName(isEnglish(player));
	}
}
