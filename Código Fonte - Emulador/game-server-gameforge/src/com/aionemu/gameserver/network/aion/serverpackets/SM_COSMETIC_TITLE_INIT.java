package com.aionemu.gameserver.network.aion.serverpackets;

/**
 * Legacy deprecated alias for {@link SM_LOGIN_EVENT_INFO} (Opcode 0x01AA / 426).
 * Binary analysis of Game.dll (0x1808D0240) proved 0x01AA is S_LOGIN_EVENT_INFO ([C resetFlag][H count] + count * 34B).
 *
 * @deprecated Use {@link SM_LOGIN_EVENT_INFO} instead.
 * @author Lost Academy Group
 */
@Deprecated
public class SM_COSMETIC_TITLE_INIT extends SM_LOGIN_EVENT_INFO {
	public SM_COSMETIC_TITLE_INIT() {
		super();
	}
}
