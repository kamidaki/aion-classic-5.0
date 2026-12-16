package com.aionemu.gameserver.model.stats.calc.functions;

import com.aionemu.gameserver.model.stats.calc.Stat2;
import com.aionemu.gameserver.model.stats.container.CreatureGameStats;
import com.aionemu.gameserver.model.stats.container.StatEnum;
import com.aionemu.gameserver.utils.stats.CalculationType;

/**
 * Adds a stat bonus derived from the current value of another stat.
 *
 * @author Lost Academy Group
 */
public class StatSynergyFunction extends StatFunction {

	private static final ThreadLocal<Integer> RECURSION_DEPTH = ThreadLocal.withInitial(() -> 0);

	private final StatEnum source;
	private final int sourceValue;
	private final int targetValue;
	private final int fixedValue;

	public StatSynergyFunction(StatEnum source, StatEnum target, int sourceValue, int targetValue, int fixedValue) {
		super(target, 0, true);
		if (sourceValue <= 0)
			throw new IllegalArgumentException("Stat synergy source value must be positive");
		this.source = source;
		this.sourceValue = sourceValue;
		this.targetValue = targetValue;
		this.fixedValue = fixedValue;
	}

	@Override
	public void apply(Stat2 stat, CalculationType... calculationTypes) {
		if (stat == null || stat.getOwner() == null || stat.getOwner().getGameStats() == null)
			return;
		int depth = RECURSION_DEPTH.get();
		if (depth > 0)
			return;
		RECURSION_DEPTH.set(depth + 1);
		try {
			int sourceCurrent = getSourceCurrent(stat.getOwner().getGameStats());
			stat.addToBonus(calculateBonus(sourceCurrent, sourceValue, targetValue, fixedValue));
		} finally {
			RECURSION_DEPTH.set(depth);
		}
	}

	private int getSourceCurrent(CreatureGameStats<?> gameStats) {
		return switch (source) {
			case MAXHP -> gameStats.getMaxHp().getCurrent();
			case BOOST_MAGICAL_SKILL -> gameStats.getMBoost().getCurrent();
			case PHYSICAL_ATTACK -> gameStats.getMainHandPAttack(CalculationType.DISPLAY).getCurrent();
			default -> throw new IllegalArgumentException("Unsupported stat synergy source: " + source);
		};
	}

	public static int calculateBonus(int sourceCurrent, int sourceValue, int targetValue, int fixedValue) {
		return fixedValue + Math.max(0, sourceCurrent) / sourceValue * targetValue;
	}

	@Override
	public int getPriority() {
		return 60;
	}
}
