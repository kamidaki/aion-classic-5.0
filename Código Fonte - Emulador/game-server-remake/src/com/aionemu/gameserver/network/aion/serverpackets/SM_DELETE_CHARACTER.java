package com.aionemu.gameserver.network.aion.serverpackets;

import com.aionemu.gameserver.network.aion.AionConnection;
import com.aionemu.gameserver.network.aion.AionServerPacket;

/**
 * Classic 5.0 S_DELETE_CHARACTER (opcode 0xC9 / 201), verified against Game.dll 0x1808C0430:
 * {@code [D resultCode][D playerObjId][D deletionEpochSeconds]}.
 *
 * @author Lost Academy Team & Durak
 */
public class SM_DELETE_CHARACTER extends AionServerPacket {

	/** Success — updates the selected character's deletion epoch ({@code +0x264}) on the client. */
	public static final int RESULT_OK = 0x00;
	/** Generic failure ({@code STR_LOGIN_ERROR_DEL_CHAR_FAIL}). */
	public static final int RESULT_FAILED = 0x01;
	/** Character does not exist ({@code STR_LOGIN_ERROR_CHAR_NOT_EXIST}). */
	public static final int RESULT_CHAR_NOT_EXIST = 0x0D;
	/** Character is already marked for deletion ({@code STR_LOGIN_ERROR_CHAR_ALREADY_DELETED}). */
	public static final int RESULT_ALREADY_DELETED = 0x0E;
	/** Character belongs to a Legion ({@code STR_GUILD_DISPERSE_STAYMODE_CANCEL_1}). */
	public static final int RESULT_GUILD_MEMBER = 0x0F;
	/** Unpurchased cash / Black Cloud Mail item pending ({@code STR_LOGINSTAGE_CHARACTER_DELETE_FAILED_UNPURCHASED_CASH}). */
	public static final int RESULT_UNPURCHASED_CASH = 0x10;
	/** Open Auction House / Global Trade listing or uncollected revenue ({@code STR_MSG_WORLD_VENDOR_REMOVE_CHARACTER_CANCEL}). */
	public static final int RESULT_AUCTION_LISTING = 0x12;
	/** Recently created deletion cooldown ({@code STR_SELECT_STAGE_MSG_INPUT_DELETE_NOW_TIME_CONDITION}). */
	public static final int RESULT_CREATION_COOLDOWN = 0x14;

	private final int resultCode;
	private final int playerObjId;
	private final int deletionTime;

	/**
	 * Constructs new <tt>SM_DELETE_CHARACTER</tt> packet with explicit result code.
	 */
	public SM_DELETE_CHARACTER(int resultCode, int playerObjId, int deletionTime) {
		this.resultCode = resultCode;
		this.playerObjId = playerObjId;
		this.deletionTime = deletionTime;
	}

	/**
	 * Constructs new <tt>SM_DELETE_CHARACTER</tt> packet (legacy overload: non-zero objectId = success).
	 */
	public SM_DELETE_CHARACTER(int playerObjId, int deletionTime) {
		this(playerObjId != 0 ? RESULT_OK : RESULT_UNPURCHASED_CASH, playerObjId, playerObjId != 0 ? deletionTime : 0);
	}

	public static SM_DELETE_CHARACTER error(int resultCode, int playerObjId) {
		return new SM_DELETE_CHARACTER(resultCode, playerObjId, 0);
	}

	public int getResultCode() {
		return resultCode;
	}

	public int getPlayerObjId() {
		return playerObjId;
	}

	public int getDeletionTime() {
		return deletionTime;
	}

	@Override
	protected void writeImpl(AionConnection con) {
		writeD(resultCode);
		writeD(playerObjId);
		writeD(deletionTime);
	}
}
