package com.aionemu.gameserver.network.aion.clientpackets;

import java.util.Set;

import com.aionemu.gameserver.model.account.Account;
import com.aionemu.gameserver.model.account.PlayerAccountData;
import com.aionemu.gameserver.model.team.legion.Legion;
import com.aionemu.gameserver.model.team.legion.LegionMember;
import com.aionemu.gameserver.network.aion.AionClientPacket;
import com.aionemu.gameserver.network.aion.AionConnection.State;
import com.aionemu.gameserver.network.aion.serverpackets.SM_LEGION_CLEAN_LOBBY;
import com.aionemu.gameserver.services.LegionService;

/**
 * Opcode wire 0x01E9 (nat 0x010B) - C_CLEAN_GUILD_IN_LOBBY (Game.dll 0x180895BC0).
 * Payload: [D legionId][D unk][C mode][D targetId][S text].
 *
 * @author Lost Academy Group
 */
public class CM_LEGION_CLEAN_LOBBY extends AionClientPacket {

	private int legionId;
	@SuppressWarnings("unused")
	private int unk;
	private int mode;
	@SuppressWarnings("unused")
	private int targetId;
	@SuppressWarnings("unused")
	private String text;

	public CM_LEGION_CLEAN_LOBBY(int opcode, Set<State> validStates) {
		super(opcode, validStates);
	}

	@Override
	protected void readImpl() {
		legionId = readD();
		unk = readD();
		mode = readUC();
		targetId = readD();
		text = getRemainingBytes() >= 2 ? readS() : "";
	}

	@Override
	protected void runImpl() {
		Account account = getConnection().getAccount();
		if (account == null || legionId <= 0) {
			sendPacket(new SM_LEGION_CLEAN_LOBBY(mode, 0, legionId));
			return;
		}
		Legion legion = LegionService.getInstance().getLegion(legionId);
		boolean authorized = false;
		if (legion != null) {
			for (PlayerAccountData pad : account.getSortedAccountsList()) {
				LegionMember member = LegionService.getInstance().getLegionMember(pad.getPlayerCommonData().getPlayerObjId());
				if (member != null && member.getLegion().getLegionId() == legionId && member.isBrigadeGeneral()) {
					authorized = true;
					break;
				}
			}
		}
		sendPacket(new SM_LEGION_CLEAN_LOBBY(mode, authorized ? 1 : 0, legionId));
	}
}
