package com.aionemu.gameserver.skillengine.effect;

import java.util.List;

import javax.xml.bind.annotation.XmlAccessType;
import javax.xml.bind.annotation.XmlAccessorType;
import javax.xml.bind.annotation.XmlAttribute;
import javax.xml.bind.annotation.XmlElement;
import javax.xml.bind.annotation.XmlType;

import com.aionemu.gameserver.skillengine.model.DispelSlotType;
import com.aionemu.gameserver.skillengine.model.DispelType;
import com.aionemu.gameserver.skillengine.model.Effect;

/**
 * @author Lost Academy Team & Durak
 */
@XmlAccessorType(XmlAccessType.FIELD)
@XmlType(name = "DispelEffect")
public class DispelEffect extends EffectTemplate {

	@XmlElement
	private List<Integer> effectids;
	@XmlElement
	private List<EffectType> effecttype;
	@XmlElement
	private List<DispelSlotType> slottype;
	@XmlAttribute
	private DispelType dispeltype;
	@XmlAttribute
	private int count;
	@XmlAttribute
	private int dpower;
	@XmlAttribute
	private int power = 100;
	@XmlAttribute(name = "dispel_level")
	private int dispelLevel = 100;

	@Override
	public void applyEffect(Effect effect) {
		if (effect.getEffected() == null || effect.getEffected().getEffectController() == null)
			return;

		if (dispeltype == null)
			return;

		if ((dispeltype == DispelType.EFFECTID || dispeltype == DispelType.EFFECTIDRANGE) && effectids == null)
			return;

		if (dispeltype == DispelType.EFFECTIDRANGE && effectids.size() < 2)
			return;

		if (dispeltype == DispelType.EFFECTTYPE && effecttype == null)
			return;

		if (dispeltype == DispelType.SLOTTYPE && slottype == null)
			return;

		int finalPower = power + dpower * effect.getSkillLevel();
		// Official Classic 5.0 XML omits count on most <dispel> entries; default to value (if specified) or 255 (all matching).
		int effectiveCount = getEffectiveCount();

		switch (dispeltype) {
			case EFFECTID:
				int removedEffects = 0;
				for (Integer effectId : effectids) {
					if (removedEffects == effectiveCount)
						break;
					if (effect.getEffected().getEffectController().removeByEffectId(effectId, dispelLevel, finalPower))
						removedEffects++;
				}
				break;
			case EFFECTIDRANGE:
				int removedEffectCount = 0;
				for (int effectId = effectids.get(0); effectId <= effectids.get(1); effectId++) {
					if (removedEffectCount == effectiveCount)
						break;
					if (effect.getEffected().getEffectController().removeByEffectId(effectId, dispelLevel, finalPower))
						removedEffectCount++;
				}
				break;
			case EFFECTTYPE:
				int remainingByType = effectiveCount;
				for (EffectType type : effecttype) {
					if (remainingByType <= 0)
						break;
					remainingByType = effect.getEffected().getEffectController().removeByDispelEffect(type, null, remainingByType, dispelLevel, finalPower);
				}
				break;
			case SLOTTYPE:
				int remainingBySlot = effectiveCount;
				for (DispelSlotType type : slottype) {
					if (remainingBySlot <= 0)
						break;
					remainingBySlot = effect.getEffected().getEffectController().removeByDispelEffect(null, type, remainingBySlot, dispelLevel, finalPower);
				}
				break;
		}
	}

	public int getEffectiveCount() {
		return count > 0 ? count : (value > 0 ? value : 255);
	}

	public DispelType getDispelType() {
		return dispeltype;
	}

	public List<Integer> getEffectIds() {
		return effectids;
	}

	public List<EffectType> getEffectTypes() {
		return effecttype;
	}
}
