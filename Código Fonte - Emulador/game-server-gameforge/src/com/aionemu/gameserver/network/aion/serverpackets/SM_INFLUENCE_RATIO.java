package com.aionemu.gameserver.network.aion.serverpackets;

import com.aionemu.gameserver.model.siege.Influence;
import com.aionemu.gameserver.model.siege.SiegeRace;
import com.aionemu.gameserver.network.aion.AionConnection;
import com.aionemu.gameserver.network.aion.AionServerPacket;
import com.aionemu.gameserver.services.SiegeService;

/**
 * @author Lost Academy Team & Durak
 */
public class SM_INFLUENCE_RATIO extends AionServerPacket {

	@Override
	protected void writeImpl(AionConnection con) {
		Influence inf = Influence.getInstance();

		// Classic 5.0 S_ABYSS_NEXT_PVP_CHANGE_TIME (0x0054) layout verified via Game.dll 0x1808d2660/0x1808d9af0 & EU PCAPs:
		// [D secondsUntilNextState][F globalElyos][F globalAsmo][F globalBalaur][H worldCount]
		// per world (19B): [D worldId][C 3][H 3][F worldElyos][F worldAsmo][F worldBalaur]
		writeD(SiegeService.getInstance().getSecondsUntilNextFortressState());
		writeF(inf.getElyosInfluenceRate());
		writeF(inf.getAsmodianInfluenceRate());
		writeF(inf.getBalaurInfluenceRate());
		writeH(inf.getInfluenceRelevantWorldIds().size());
		for (int worldId : inf.getInfluenceRelevantWorldIds()) {
			writeD(worldId);
			writeC(3);
			writeH(3);
			writeF(inf.getWorldInfluenceRate(worldId, SiegeRace.ELYOS));
			writeF(inf.getWorldInfluenceRate(worldId, SiegeRace.ASMODIANS));
			writeF(inf.getWorldInfluenceRate(worldId, SiegeRace.BALAUR));
		}
	}
}
