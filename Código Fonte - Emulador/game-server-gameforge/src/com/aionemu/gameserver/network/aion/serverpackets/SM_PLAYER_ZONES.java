package com.aionemu.gameserver.network.aion.serverpackets;

import com.aionemu.gameserver.network.aion.AionConnection;
import com.aionemu.gameserver.network.aion.AionServerPacket;

/**
 * SM_PLAYER_ZONES (opcode 215 / 0xD7, S_SKILL_PENALTY_STATUS).
 * Enviado pelo servidor oficial Classic 5.0 para definir ou limpar penalidade de habilidade de zona.
 *
 * Formato exato verificado no Game.dll 5.0 (0x1808B17C0) e PCAP oficial (11 bytes de corpo):
 *   writeC(active)          — 0 = limpa estado de penalidade; != 0 = ativa
 *   writeC(flag1)           — flag auxiliar 1
 *   writeC(flag2)           — flag auxiliar 2
 *   writeD(durationMs)      — duracao em ms (cliente divide por 1000.0)
 *   writeD(penaltyRegionId) — identificador da regiao de penalidade (0 = sem penalidade)
 *
 * @author Lost Academy Team / Durak
 */
public class SM_PLAYER_ZONES extends AionServerPacket {

	private final boolean active;
	private final int flag1;
	private final int flag2;
	private final int durationMs;
	private final int penaltyRegionId;

	/**
	 * @param penaltyRegionId id da regiao de penalidade de habilidade (0 = limpar penalidade)
	 */
	public SM_PLAYER_ZONES(int penaltyRegionId) {
		this(penaltyRegionId != 0, 0, 0, 0, penaltyRegionId);
	}

	public SM_PLAYER_ZONES(boolean active, int flag1, int flag2, int durationMs, int penaltyRegionId) {
		this.active = active;
		this.flag1 = flag1;
		this.flag2 = flag2;
		this.durationMs = durationMs;
		this.penaltyRegionId = penaltyRegionId;
	}

	@Override
	protected void writeImpl(AionConnection con) {
		writeC(active ? 1 : 0);
		writeC(flag1);
		writeC(flag2);
		writeD(durationMs);
		writeD(penaltyRegionId);
	}
}
