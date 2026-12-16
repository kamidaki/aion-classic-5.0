package com.aionemu.gameserver.dataholders;

import java.util.ArrayList;
import java.util.Collections;
import java.util.HashMap;
import java.util.List;
import java.util.Map;

import javax.xml.bind.Unmarshaller;
import javax.xml.bind.annotation.XmlAccessType;
import javax.xml.bind.annotation.XmlAccessorType;
import javax.xml.bind.annotation.XmlAttribute;
import javax.xml.bind.annotation.XmlElement;
import javax.xml.bind.annotation.XmlRootElement;
import javax.xml.bind.annotation.XmlTransient;
import javax.xml.bind.annotation.XmlType;

import com.aionemu.gameserver.model.stats.container.StatEnum;

/**
 * Canonical Classic 5.0 Legion Buff Trees imported from PC/client_guild_buff.xml and guild/client_guild_buff_config.xml.
 *
 * @author Lost Academy Group
 */
@XmlRootElement(name = "legion_buffs")
@XmlAccessorType(XmlAccessType.FIELD)
public class LegionBuffData {

	@XmlAttribute(name = "init_quna", required = true)
	private int initQuna = 400;

	@XmlElement(name = "tree")
	private List<TreeTemplate> trees = new ArrayList<>();

	@XmlTransient
	private final Map<Integer, TreeTemplate> treeById = new HashMap<>();

	void afterUnmarshal(Unmarshaller u, Object parent) {
		if (trees != null) {
			for (TreeTemplate tree : trees) {
				tree.index();
				treeById.put(tree.getId(), tree);
			}
		}
		trees = null;
	}

	public int getInitQuna() {
		return initQuna;
	}

	public TreeTemplate getTree(int treeId) {
		return treeById.get(treeId);
	}

	public StepTemplate getStep(int treeId, int stepId) {
		TreeTemplate tree = treeById.get(treeId);
		return tree == null ? null : tree.getStep(stepId);
	}

	public EnchantTemplate getEnchant(int treeId, int stepId, int choiceId, int enchantLevel) {
		StepTemplate step = getStep(treeId, stepId);
		if (step == null)
			return null;
		ChoiceTemplate choice = step.getChoice(choiceId);
		return choice == null ? null : choice.getEnchant(enchantLevel);
	}

	public Map<Integer, TreeTemplate> getTrees() {
		return Collections.unmodifiableMap(treeById);
	}

	public int size() {
		return treeById.size();
	}

	@XmlAccessorType(XmlAccessType.FIELD)
	@XmlType(name = "LegionBuffTree")
	public static class TreeTemplate {

		@XmlAttribute(required = true)
		private int id;

		@XmlAttribute(required = true)
		private String name;

		@XmlAttribute(name = "level_restrict", required = true)
		private int levelRestrict;

		@XmlAttribute(name = "active_price", required = true)
		private int activePrice;

		@XmlAttribute(name = "buy_price", required = true)
		private int buyPrice;

		@XmlAttribute(name = "duration_minutes", required = true)
		private int durationMinutes;

		@XmlAttribute(name = "max_step", required = true)
		private int maxStep;

		@XmlElement(name = "step")
		private List<StepTemplate> steps = new ArrayList<>();

		@XmlTransient
		private final Map<Integer, StepTemplate> stepById = new HashMap<>();

		void index() {
			if (steps != null) {
				for (StepTemplate step : steps) {
					step.index();
					stepById.put(step.getId(), step);
				}
			}
			steps = null;
		}

		public int getId() {
			return id;
		}

		public String getName() {
			return name;
		}

		public int getLevelRestrict() {
			return levelRestrict;
		}

		public int getActivePrice() {
			return activePrice;
		}

		public int getBuyPrice() {
			return buyPrice;
		}

		public int getDurationMinutes() {
			return durationMinutes;
		}

		public int getMaxStep() {
			return maxStep;
		}

		public StepTemplate getStep(int stepId) {
			return stepById.get(stepId);
		}
	}

	@XmlAccessorType(XmlAccessType.FIELD)
	@XmlType(name = "LegionBuffStep")
	public static class StepTemplate {

		@XmlAttribute(required = true)
		private int id;

		@XmlAttribute(required = true)
		private int price1;

		@XmlAttribute(required = true)
		private int price2;

		@XmlAttribute(required = true)
		private int price3;

		@XmlAttribute(required = true)
		private int price4;

		@XmlAttribute(required = true)
		private int price5;

		@XmlElement(name = "choice")
		private List<ChoiceTemplate> choices = new ArrayList<>();

		@XmlTransient
		private final Map<Integer, ChoiceTemplate> choiceById = new HashMap<>();

		void index() {
			if (choices != null) {
				for (ChoiceTemplate choice : choices) {
					choice.index();
					choiceById.put(choice.getId(), choice);
				}
			}
			choices = null;
		}

		public int getId() {
			return id;
		}

		public int getOpenPrice(int enchantLevel) {
			return switch (enchantLevel) {
				case 1 -> price1;
				case 2 -> price2;
				case 3 -> price3;
				case 4 -> price4;
				case 5 -> price5;
				default -> -1;
			};
		}

		public ChoiceTemplate getChoice(int choiceId) {
			return choiceById.get(choiceId);
		}
	}

	@XmlAccessorType(XmlAccessType.FIELD)
	@XmlType(name = "LegionBuffChoice")
	public static class ChoiceTemplate {

		@XmlAttribute(required = true)
		private int id;

		@XmlElement(name = "enchant")
		private List<EnchantTemplate> enchants = new ArrayList<>();

		@XmlTransient
		private final Map<Integer, EnchantTemplate> enchantByLevel = new HashMap<>();

		void index() {
			if (enchants != null) {
				for (EnchantTemplate ench : enchants) {
					ench.resolveStat();
					enchantByLevel.put(ench.getLevel(), ench);
				}
			}
			enchants = null;
		}

		public int getId() {
			return id;
		}

		public EnchantTemplate getEnchant(int level) {
			return enchantByLevel.get(level);
		}
	}

	@XmlAccessorType(XmlAccessType.FIELD)
	@XmlType(name = "LegionBuffEnchant")
	public static class EnchantTemplate {

		@XmlAttribute(required = true)
		private int level;

		@XmlAttribute(required = true)
		private String stat;

		@XmlAttribute(name = "client_stat_id", required = true)
		private int clientStatId;

		@XmlAttribute(required = true)
		private int value;

		@XmlAttribute(required = true)
		private boolean percent;

		@XmlTransient
		private StatEnum statEnum;

		void resolveStat() {
			this.statEnum = StatEnum.valueOf(stat);
		}

		public int getLevel() {
			return level;
		}

		public StatEnum getStatEnum() {
			return statEnum;
		}

		public int getClientStatId() {
			return clientStatId;
		}

		public int getValue() {
			return value;
		}

		public boolean isPercent() {
			return percent;
		}
	}
}
