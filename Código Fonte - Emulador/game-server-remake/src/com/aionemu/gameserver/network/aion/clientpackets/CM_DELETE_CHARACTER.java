package com.aionemu.gameserver.network.aion.clientpackets;

import java.util.Set;

import com.aionemu.gameserver.model.account.Account;
import com.aionemu.gameserver.model.account.PlayerAccountData;
import com.aionemu.gameserver.network.aion.AionClientPacket;
import com.aionemu.gameserver.network.aion.AionConnection;
import com.aionemu.gameserver.network.aion.AionConnection.State;
import com.aionemu.gameserver.network.aion.serverpackets.SM_CHARACTER_LIST;
import com.aionemu.gameserver.network.aion.serverpackets.SM_DELETE_CHARACTER;
import com.aionemu.gameserver.services.AccountService;
import com.aionemu.gameserver.services.LegionService;
import com.aionemu.gameserver.services.globaltrade.GlobalTradeService;
import com.aionemu.gameserver.services.player.PlayerService;

/**
 * @author Lost Academy Team & Durak
 */
public class CM_DELETE_CHARACTER extends AionClientPacket {

	private int playOk2;
	/**
	 * ObjectId of character that should be deleted.
	 */
	private int chaOid;

	public CM_DELETE_CHARACTER(int opcode, Set<State> validStates) {
		super(opcode, validStates);
	}

	@Override
	protected void readImpl() {
		playOk2 = readD();
		chaOid = readD();
	}

	private static final org.slf4j.Logger log = org.slf4j.LoggerFactory.getLogger(CM_DELETE_CHARACTER.class);

	@Override
	protected void runImpl() {
		processDelete(getConnection(), playOk2, chaOid, true);
	}

	/**
	 * Unified character deletion handler used by both {@link CM_DELETE_CHARACTER} and {@link CM_CHARACTER_PASSKEY}.
	 * <p>
	 * Matches official Classic 5.0 {@code Game.dll} ({@code 0x1808C0430} S_DELETE_CHARACTER &amp; {@code 0x18089F9F9} S_CHARACTER_LIST):
	 * <ul>
	 *   <li>Blocking errors in {@code AUTHED} state MUST use {@link SM_DELETE_CHARACTER} result codes (13/14/15/18) — {@code SM_SYSTEM_MESSAGE} is ignored on the lobby screen.</li>
	 *   <li>Countdown deletion (level &gt;= min level &amp; time &gt; 0) returns {@code SM_DELETE_CHARACTER(0, chaOid, deletionEpochSec)} so the client displays {@code STR_WAIT_CHAR_DELETING} countdown and enables Cancel Deletion.</li>
	 *   <li>Immediate deletion (or expired timer) removes the character and pushes refreshed {@link SM_CHARACTER_LIST} packets because {@code S_DELETE_CHARACTER(0, oid, 0)} resets {@code deletionTime = 0} and never removes the character from {@code charList}.</li>
	 * </ul>
	 */
	public static void processDelete(AionConnection conn, int playOk2, int chaOid, boolean allowFieldSwap) {
		if (conn == null) {
			return;
		}
		Account account = conn.getAccount();
		if (account == null) {
			log.warn("CM_DELETE_CHARACTER: Account e null!");
			return;
		}

		log.debug("CM_DELETE_CHARACTER: Recebido pedido de delecao: playOk2={}, chaOid={}", playOk2, chaOid);

		PlayerAccountData playerAccData = account.getPlayerAccountData(chaOid);
		if (playerAccData == null && allowFieldSwap) {
			// Suporte a inversao de campos no 5.0 Classic (chaOid enviado antes de playOk2)
			playerAccData = account.getPlayerAccountData(playOk2);
			if (playerAccData != null) {
				int tmp = chaOid;
				chaOid = playOk2;
				playOk2 = tmp;
				log.warn("CM_DELETE_CHARACTER: Inversao detectada: chaOid ajustado para {}", chaOid);
			}
		}

		int effectivePlayOk2 = playOk2 != 0 ? playOk2 : conn.getLastPlayOk2();
		if (playOk2 != 0) {
			conn.setLastPlayOk2(playOk2);
		}

		if (playerAccData == null) {
			log.warn("CM_DELETE_CHARACTER: Personagem nao encontrado na conta {} para chaOid={} ou playOk2={}",
					account.getId(), chaOid, playOk2);
			conn.sendPacket(SM_DELETE_CHARACTER.error(SM_DELETE_CHARACTER.RESULT_CHAR_NOT_EXIST, chaOid));
			SM_CHARACTER_LIST.of(account, effectivePlayOk2).forEach(conn::sendPacket);
			return;
		}

		if (LegionService.getInstance().getLegionMember(playerAccData.getPlayerCommonData()) != null) {
			log.info("CM_DELETE_CHARACTER: Delecao recusada para {} (membro de Legion).", chaOid);
			conn.sendPacket(SM_DELETE_CHARACTER.error(SM_DELETE_CHARACTER.RESULT_GUILD_MEMBER, chaOid));
			return;
		}
		if (GlobalTradeService.getInstance().hasOpenListings(playerAccData.getPlayerCommonData().getPlayerObjId())) {
			log.info("CM_DELETE_CHARACTER: Delecao recusada para {} (anuncios/receitas abertos no Auction House).", chaOid);
			conn.sendPacket(SM_DELETE_CHARACTER.error(SM_DELETE_CHARACTER.RESULT_AUCTION_LISTING, chaOid));
			return;
		}
		if (playerAccData.getDeletionDate() != null && playerAccData.getDeletionDate().getTime() > System.currentTimeMillis()) {
			log.info("CM_DELETE_CHARACTER: Personagem {} ja esta marcado para delecao.", chaOid);
			conn.sendPacket(SM_DELETE_CHARACTER.error(SM_DELETE_CHARACTER.RESULT_ALREADY_DELETED, chaOid));
			return;
		}

		boolean isDeleted = PlayerService.deletePlayer(playerAccData);
		AccountService.invalidateCache(account.getId());
		if (isDeleted) {
			account.removePlayerAccountData(chaOid);
			// Push refreshed S_CHARACTER_LIST (type 0 clears charList & resets selection; type 2 selects index 0,
			// which Account.getSortedAccountsList() keeps as a valid non-deleting character).
			SM_CHARACTER_LIST.of(account, effectivePlayOk2).forEach(conn::sendPacket);
			log.info("CM_DELETE_CHARACTER: O personagem {} foi deletado imediatamente e lista atualizada.", chaOid);
		} else {
			int deletionEpochSec = playerAccData.getDeletionTimeInSeconds();
			conn.sendPacket(new SM_DELETE_CHARACTER(SM_DELETE_CHARACTER.RESULT_OK, chaOid, deletionEpochSec));
			log.info("CM_DELETE_CHARACTER: O personagem {} foi marcado para delecao com timer (epoch={}).", chaOid, deletionEpochSec);
			PlayerService.scheduleCharacterDeletion(conn, chaOid, playerAccData.getDeletionDate().getTime());
		}
	}
}
