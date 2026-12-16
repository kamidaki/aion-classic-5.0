package com.aionemu.gameserver.services.player;

import java.sql.Connection;
import java.sql.PreparedStatement;
import java.sql.ResultSet;
import java.sql.SQLException;
import java.sql.Statement;
import java.util.concurrent.ConcurrentHashMap;

import org.slf4j.Logger;
import org.slf4j.LoggerFactory;

import com.aionemu.commons.database.DatabaseFactory;
import com.aionemu.gameserver.model.Race;
import com.aionemu.gameserver.model.gameobjects.Npc;
import com.aionemu.gameserver.model.gameobjects.player.Player;
import com.aionemu.gameserver.model.gameobjects.player.RequestResponseHandler;
import com.aionemu.gameserver.network.aion.serverpackets.SM_CONQUEROR_PROTECTOR;
import com.aionemu.gameserver.network.aion.serverpackets.SM_DIALOG_WINDOW;
import com.aionemu.gameserver.network.aion.serverpackets.SM_QUESTION_WINDOW;
import com.aionemu.gameserver.network.aion.serverpackets.SM_SYSTEM_MESSAGE;
import com.aionemu.gameserver.services.item.ItemPacketService.ItemUpdateType;
import com.aionemu.gameserver.utils.PacketSendUtility;
import com.aionemu.gameserver.utils.PositionUtil;
import com.aionemu.gameserver.utils.ThreadPoolManager;

/**
 * Classic 5.0 Slayer / Serial Killer Purification Service (client_serial_killer.xml).
 * <p>
 * Gerencia os pontos de Slayer acumulados ao abater jogadores de nível muito inferior em território inimigo
 * (Azphel's Curse / Ariel's Curse — rank 1; Azphel's / Ariel's Divine Punishment — rank 2) e o ritual oficial de
 * purificação ("Resolution" / HACTION_PURIFY = 79) realizado em Jucleas (203752, Sanctum) e Balder (204075, Pandaemonium).
 *
 * @author Lost Academy Group
 */
public class SlayerService {

	private static final Logger log = LoggerFactory.getLogger(SlayerService.class);

	/** Skills oficiais de debuff de Slayer no client_skills.xml do Classic 5.0 */
	public static final int SKILL_SLAYER_LIGHT_G1 = 8600;
	public static final int SKILL_SLAYER_LIGHT_G2 = 8601;
	public static final int SKILL_SLAYER_DARK_G1 = 8602;
	public static final int SKILL_SLAYER_DARK_G2 = 8603;

	public static final int RANK1_THRESHOLD = 1;
	public static final int RANK2_THRESHOLD = 5;
	public static final int LEVEL_DIFF_THRESHOLD = 10;
	public static final long PURIFY_KINAH_PER_POINT_G1 = 10_000L;
	public static final long PURIFY_KINAH_PER_POINT_G2 = 25_000L;
	public static final long PURIFY_MIN_FEE = 10_000L;

	private static final ConcurrentHashMap<Integer, Integer> slayerPointsCache = new ConcurrentHashMap<>();
	private static volatile boolean tablesInitialized;

	private SlayerService() {
	}

	public static SlayerService getInstance() {
		return SingletonHolder.INSTANCE;
	}

	private static final class SingletonHolder {
		static final SlayerService INSTANCE = new SlayerService();
	}

	/**
	 * Calcula o rank Slayer conforme client_serial_killer.xml (0 = normal, 1 = Cursed Intruder, 2 = Divinely Punished Intruder).
	 */
	public int getSlayerRank(int points) {
		if (points >= RANK2_THRESHOLD)
			return 2;
		if (points >= RANK1_THRESHOLD)
			return 1;
		return 0;
	}

	public int getSlayerPoints(Player player) {
		if (player == null)
			return 0;
		return slayerPointsCache.computeIfAbsent(player.getObjectId(), this::loadPoints);
	}

	public boolean hasSlayerDebuff(Player player) {
		if (player == null || player.getEffectController() == null)
			return false;
		var ec = player.getEffectController();
		return ec.hasAbnormalEffect(SKILL_SLAYER_LIGHT_G1)
			|| ec.hasAbnormalEffect(SKILL_SLAYER_LIGHT_G2)
			|| ec.hasAbnormalEffect(SKILL_SLAYER_DARK_G1)
			|| ec.hasAbnormalEffect(SKILL_SLAYER_DARK_G2);
	}

	public long calculatePurifyCost(int points, boolean hasActiveDebuff) {
		int effectivePoints = points > 0 ? points : (hasActiveDebuff ? 1 : 0);
		if (effectivePoints <= 0)
			return 0L;
		long perPoint = getSlayerRank(effectivePoints) >= 2 ? PURIFY_KINAH_PER_POINT_G2 : PURIFY_KINAH_PER_POINT_G1;
		return Math.max(PURIFY_MIN_FEE, effectivePoints * perPoint);
	}

	/**
	 * Registra abates em território inimigo de alvos com grande diferença de nível.
	 */
	public void onPvpKill(Player winner, Player victim) {
		if (winner == null || victim == null || winner.getRace() == victim.getRace())
			return;
		if (winner.getLevel() - victim.getLevel() < LEVEL_DIFF_THRESHOLD)
			return;
		if (!isEnemyTerritory(winner.getRace(), winner.getWorldId()))
			return;

		int oldPoints = getSlayerPoints(winner);
		int oldRank = getSlayerRank(oldPoints);
		int newPoints = oldPoints + 1;
		int newRank = getSlayerRank(newPoints);

		slayerPointsCache.put(winner.getObjectId(), newPoints);
		savePointsAsync(winner.getObjectId(), newPoints);

		if (newRank != oldRank) {
			PacketSendUtility.sendPacket(winner, new SM_CONQUEROR_PROTECTOR(newRank));
			PacketSendUtility.sendPacket(winner, SM_SYSTEM_MESSAGE.STR_MSG_SLAYER_UPGRADE_LEVEL(String.valueOf(newRank)));
		}
	}

	public void onEnterWorld(Player player) {
		if (player == null)
			return;
		int rank = getSlayerRank(getSlayerPoints(player));
		if (rank > 0) {
			PacketSendUtility.sendPacket(player, new SM_CONQUEROR_PROTECTOR(rank));
		}
	}

	/**
	 * Manipula o botão "Resolution" (DialogAction.PURIFY = 79) em Jucleas (203752) e Balder (204075).
	 */
	public void requestPurify(Player player, Npc npc) {
		if (player == null || npc == null || !player.isOnline())
			return;

		int points = getSlayerPoints(player);
		boolean hasDebuff = hasSlayerDebuff(player);
		if (points <= 0 && !hasDebuff) {
			PacketSendUtility.sendPacket(player, SM_SYSTEM_MESSAGE.STR_MSG_PURIFY_DONOT());
			PacketSendUtility.sendPacket(player, new SM_DIALOG_WINDOW(npc.getObjectId(), 0));
			return;
		}

		final long cost = calculatePurifyCost(points, hasDebuff);
		RequestResponseHandler<Npc> handler = new RequestResponseHandler<>(npc) {

			@Override
			public void acceptRequest(Npc requester, Player responder) {
				if (!responder.isOnline() || !PositionUtil.isInRange(responder, requester, 15))
					return;
				int currentPoints = getSlayerPoints(responder);
				boolean currentDebuff = hasSlayerDebuff(responder);
				if (currentPoints <= 0 && !currentDebuff) {
					PacketSendUtility.sendPacket(responder, SM_SYSTEM_MESSAGE.STR_MSG_PURIFY_DONOT());
					return;
				}
				long currentCost = calculatePurifyCost(currentPoints, currentDebuff);
				if (!responder.getInventory().tryDecreaseKinah(currentCost, ItemUpdateType.DEC_KINAH_BUY)) {
					PacketSendUtility.sendPacket(responder, SM_SYSTEM_MESSAGE.STR_MSG_PURIFY_NOMONEY());
					return;
				}
				clearSlayerStatus(responder);
				PacketSendUtility.sendPacket(responder, SM_SYSTEM_MESSAGE.STR_MSG_PURIFY_SUCCESS());
				log.info("[SlayerPurify] {} purificou {} pontos Slayer em {} por {} Kinah.",
					responder.getName(), currentPoints, requester.getNpcId(), currentCost);
			}
		};

		if (player.getResponseRequester().putRequest(SM_QUESTION_WINDOW.STR_UI_PURIFY, handler)) {
			PacketSendUtility.sendPacket(player, new SM_QUESTION_WINDOW(SM_QUESTION_WINDOW.STR_UI_PURIFY, npc.getObjectId(), 0, String.valueOf(cost)));
		}
	}

	public void clearSlayerStatus(Player player) {
		slayerPointsCache.put(player.getObjectId(), 0);
		savePointsAsync(player.getObjectId(), 0);
		if (player.getEffectController() != null) {
			player.getEffectController().removeEffect(SKILL_SLAYER_LIGHT_G1);
			player.getEffectController().removeEffect(SKILL_SLAYER_LIGHT_G2);
			player.getEffectController().removeEffect(SKILL_SLAYER_DARK_G1);
			player.getEffectController().removeEffect(SKILL_SLAYER_DARK_G2);
		}
		PacketSendUtility.sendPacket(player, new SM_CONQUEROR_PROTECTOR(0));
	}

	/**
	 * Permite que testes ou comandos definam pontos Slayer em memória sem depender de banco.
	 */
	public void setSlayerPointsForTest(int playerId, int points) {
		slayerPointsCache.put(playerId, Math.max(0, points));
	}

	private static boolean isEnemyTerritory(Race race, int worldId) {
		if (race == Race.ELYOS) {
			return worldId == 220020000 || worldId == 220040000 || worldId == 220070000;
		}
		if (race == Race.ASMODIANS) {
			return worldId == 210020000 || worldId == 210040000 || worldId == 210050000;
		}
		return false;
	}

	private void ensureTable() {
		if (tablesInitialized)
			return;
		synchronized (SlayerService.class) {
			if (tablesInitialized)
				return;
			try (Connection con = DatabaseFactory.getConnection(); Statement st = con.createStatement()) {
				st.executeUpdate("CREATE TABLE IF NOT EXISTS player_slayer_points ("
					+ "player_id INTEGER NOT NULL PRIMARY KEY, "
					+ "slayer_points INTEGER NOT NULL DEFAULT 0, "
					+ "updated_at BIGINT NOT NULL DEFAULT 0)");
				tablesInitialized = true;
			} catch (SQLException e) {
				log.warn("[SlayerPurify] Falha ao inicializar tabela player_slayer_points: {}", e.getMessage());
			}
		}
	}

	private int loadPoints(int playerId) {
		ensureTable();
		try (Connection con = DatabaseFactory.getConnection();
			PreparedStatement ps = con.prepareStatement("SELECT slayer_points FROM player_slayer_points WHERE player_id = ?")) {
			ps.setInt(1, playerId);
			try (ResultSet rs = ps.executeQuery()) {
				if (rs.next()) {
					return Math.max(0, rs.getInt("slayer_points"));
				}
			}
		} catch (SQLException e) {
			log.debug("[SlayerPurify] Erro ao carregar pontos Slayer de {}: {}", playerId, e.getMessage());
		}
		return 0;
	}

	private void savePointsAsync(int playerId, int points) {
		ThreadPoolManager.getInstance().execute(() -> {
			ensureTable();
			long now = System.currentTimeMillis();
			try (Connection con = DatabaseFactory.getConnection()) {
				try (PreparedStatement upd = con.prepareStatement("UPDATE player_slayer_points SET slayer_points = ?, updated_at = ? WHERE player_id = ?")) {
					upd.setInt(1, points);
					upd.setLong(2, now);
					upd.setInt(3, playerId);
					if (upd.executeUpdate() > 0)
						return;
				}
				try (PreparedStatement ins = con.prepareStatement("INSERT INTO player_slayer_points (player_id, slayer_points, updated_at) VALUES (?, ?, ?)")) {
					ins.setInt(1, playerId);
					ins.setInt(2, points);
					ins.setLong(3, now);
					ins.executeUpdate();
				}
			} catch (SQLException e) {
				log.debug("[SlayerPurify] Erro ao salvar pontos Slayer de {}: {}", playerId, e.getMessage());
			}
		});
	}
}
