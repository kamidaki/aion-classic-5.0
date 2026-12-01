package com.aionemu.gameserver.utils.chathandlers;

import com.aionemu.gameserver.model.gameobjects.player.Player;
import com.aionemu.gameserver.services.CommandsAccessService;

/**
 * @author Lost Academy Team & Durak
 */
public abstract class PlayerCommand extends ChatCommand {

	public final static String PREFIX = ".";

	/**
	 * Registers a new player command.
	 * 
	 * @param alias
	 *          the command name
	 * @param description
	 *          description what the command does
	 */
	public PlayerCommand(String alias, String description) {
		super(PREFIX, alias, description);
	}

	@Override
	public boolean validateAccess(Player player) {
		boolean hasAccess = getLevel() == 0 || player.hasAccess(getLevel()) || CommandsAccessService.hasAccess(player.getObjectId(), getAliasForLevel());
		if (!hasAccess && player.isStaff())
			sendInfo(player, "<You need access level " + getLevel() + " or higher to use " + getAliasWithPrefix() + ">");
		return hasAccess;
	}

	@Override
	boolean process(Player player, String... params) {
		if (!validateAccess(player))
			return player.isStaff(); // return false for regular players, so chat will send entered text (this way you can't guess commands without rights)

		if (!run(player, params))
			sendInfo(player, "<Error while executing command>");

		return true;
	}
}
