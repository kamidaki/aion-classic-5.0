package com.aionemu.gameserver.skillengine.effect;

import javax.xml.bind.annotation.XmlAccessType;
import javax.xml.bind.annotation.XmlAccessorType;
import javax.xml.bind.annotation.XmlAttribute;
import javax.xml.bind.annotation.XmlType;

import com.aionemu.gameserver.configs.main.GeoDataConfig;
import com.aionemu.gameserver.controllers.movement.PlayerMoveController;
import com.aionemu.gameserver.geoEngine.math.Vector3f;
import com.aionemu.gameserver.model.gameobjects.Creature;
import com.aionemu.gameserver.skillengine.model.DashStatus;
import com.aionemu.gameserver.skillengine.model.Effect;
import com.aionemu.gameserver.skillengine.model.EffectReserved;
import com.aionemu.gameserver.skillengine.model.EffectReserved.ResourceType;
import com.aionemu.gameserver.utils.PositionUtil;
import com.aionemu.gameserver.world.World;
import com.aionemu.gameserver.world.geo.GeoService;

/**
 * Classic 5.0 {@code BlinkAtk}: leaps backward away from the target without inflicting a separate physical weapon hit
 * (damage is handled by the chained effect such as {@code SpellATK_Instant} with {@code preeffect="1"}, e.g. Luminess Instant Leap).
 *
 * @author Lost Academy Group
 */
@XmlAccessorType(XmlAccessType.FIELD)
@XmlType(name = "BlinkAtkEffect")
public class BlinkAtkEffect extends EffectTemplate {

	@XmlAttribute(name = "distance")
	private float distance;

	@Override
	public void calculate(Effect effect) {
		if (!super.calculate(effect, null, null))
			return;
		// Only perform the blink once for the primary target (guard against AoE multi-teleport).
		if (effect.getSkill() != null && effect.getSkill().getFirstTarget() != null
			&& effect.getEffected() != null && !effect.getEffected().equals(effect.getSkill().getFirstTarget())) {
			effect.setReserveds(new EffectReserved(position, 0, ResourceType.HP, false, false), false);
			return;
		}
		effect.setDashStatus(DashStatus.BACKDASH);
		Creature effector = effect.getEffector();
		Creature effected = effect.getEffected();
		byte h = effected != null && !effected.equals(effector)
			? PositionUtil.getHeadingTowards(effector, effected)
			: effector.getHeading();
		float inverseAngle = PositionUtil.convertHeadingToAngle(h) + 180f;
		float dist = distance > 0 ? distance : 15f;
		Vector3f closestCollision = GeoService.getInstance().findMovementCollision(effector, inverseAngle, dist);
		float targetX = closestCollision.getX();
		float targetY = closestCollision.getY();
		float targetZ = closestCollision.getZ();
		if (GeoDataConfig.NAVIGATION_ENABLE) {
			float navZ = GeoService.getInstance().getNavigationSurfaceZ(effector.getWorldId(), targetX, targetY, targetZ);
			if (!Float.isNaN(navZ))
				targetZ = navZ;
		}
		if (effect.getSkill() != null)
			effect.getSkill().setTargetPosition(targetX, targetY, targetZ, h);
		World.getInstance().updatePosition(effector, targetX, targetY, targetZ, h);
		if (effect.getSkill() != null && effector.getMoveController() instanceof PlayerMoveController pmc)
			pmc.setHasMovedByRandomMoveLocEffect(effect.getSkill());
		effect.setReserveds(new EffectReserved(position, 0, ResourceType.HP, false, false), false);
	}

	@Override
	public void applyEffect(Effect effect) {
		// Position is updated during calculate (matching BackDashEffect) so SM_CASTSPELL_RESULT carries the destination coordinates.
	}
}
