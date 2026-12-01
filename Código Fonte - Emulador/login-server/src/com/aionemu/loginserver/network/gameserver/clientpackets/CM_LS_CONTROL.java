package com.aionemu.loginserver.network.gameserver.clientpackets;

import com.aionemu.loginserver.dao.AccountDAO;
import com.aionemu.loginserver.model.Account;
import com.aionemu.loginserver.network.gameserver.GsClientPacket;
import com.aionemu.loginserver.network.gameserver.serverpackets.SM_LS_CONTROL_RESPONSE;

/**
 * @author Lost Academy Team & Durak
 */
public class CM_LS_CONTROL extends GsClientPacket {

	private byte type, param;
	private int accountId, adminId;

	@Override
	protected void readImpl() {
		type = readC();
		param = readC();
		accountId = readD();
		adminId = readD();
	}

	@Override
	protected void runImpl() {
		Account account = AccountDAO.getAccount(accountId);
		if (account == null || type != 1) {
			sendPacket(new SM_LS_CONTROL_RESPONSE(type, param, accountId, adminId, false));
			return;
		}
		account.setAccessLevel(param);
		boolean result = AccountDAO.updateAccount(account);
		sendPacket(new SM_LS_CONTROL_RESPONSE(type, param, account.getId(), adminId, result));
	}
}
