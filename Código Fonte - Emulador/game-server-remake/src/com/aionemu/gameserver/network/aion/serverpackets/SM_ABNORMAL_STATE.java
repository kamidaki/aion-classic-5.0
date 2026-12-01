package com.aionemu.gameserver.network.aion.serverpackets;

import java.util.Collection;
import java.util.List;

import com.aionemu.gameserver.network.aion.AionConnection;
import com.aionemu.gameserver.network.aion.AionServerPacket;
import com.aionemu.gameserver.skillengine.model.Effect;
import com.aionemu.gameserver.skillengine.model.SkillTargetSlot;

/**
 * S_ABNORMAL_STATUS (0x31). 5.0 oficial: cabeçalho de 15 b e 23 b por efeito.
 * Filtra estritamente pela máscara de slots e exclui NOSHOW/NONE para evitar duplicação de ícones no cliente.
 *
 * @author Lost Academy Team & Durak
 */
public class SM_ABNORMAL_STATE extends AionServerPacket {

	private final List<Effect> filtered;
	private final int abnormals;
	private final int slot;
	private final Effect changed;

	public SM_ABNORMAL_STATE(Collection<Effect> effects, int abnormals, int slot) {
		this(effects, abnormals, slot, null);
	}

	/**
	 * @param changed
	 *          efeito que acabou de entrar, marcado como novo (1); null (atualização completa) ou remoção marca todos como 0
	 */
	public SM_ABNORMAL_STATE(Collection<Effect> effects, int abnormals, int slot, Effect changed) {
		int safeSlot = (slot == SkillTargetSlot.NONE.getId()) ? SkillTargetSlot.NOSHOW.getId() : slot;
		this.slot = safeSlot;
		this.abnormals = abnormals;
		this.changed = changed;
		this.filtered = effects.stream()
			.filter(e -> isDisplayable(e) && (safeSlot == SkillTargetSlot.FULLSLOTS || (safeSlot & e.getTargetSlot().getId()) != 0))
			.toList();
	}

	private static boolean isDisplayable(Effect e) {
		if (e == null)
			return false;
		SkillTargetSlot ts = e.getTargetSlot();
		return ts != null && ts != SkillTargetSlot.NOSHOW && ts != SkillTargetSlot.NONE;
	}

	@Override
	protected void writeImpl(AionConnection con) {
		writeD(abnormals);
		writeD(0);
		writeD(0); // 4.5
		writeC(slot);
		writeH(filtered.size());

		for (Effect effect : filtered) {
			writeD(effect.getEffectorId());
			writeD(SM_ABNORMAL_EFFECT.effectorTemplateId(effect.getEffector()));
			writeH(effect.getSkillId());
			writeC(effect.getSkillLevel());
			writeC(effect.getTargetSlot().ordinal());
			writeD(effect.getRemainingTimeToDisplay());
			writeD(effect.getCarvedSignet());
			writeH(0);
			writeC(changed != null && changed == effect ? 1 : 0);
		}
	}
}
