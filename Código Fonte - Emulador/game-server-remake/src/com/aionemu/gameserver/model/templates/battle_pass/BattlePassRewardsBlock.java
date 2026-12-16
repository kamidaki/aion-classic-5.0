package com.aionemu.gameserver.model.templates.battle_pass;

import java.util.Collections;
import java.util.List;

import javax.xml.bind.annotation.XmlAccessType;
import javax.xml.bind.annotation.XmlAccessorType;
import javax.xml.bind.annotation.XmlAttribute;
import javax.xml.bind.annotation.XmlElement;
import javax.xml.bind.annotation.XmlType;

/**
 * @author Lost Academy Group
 */
@XmlAccessorType(XmlAccessType.FIELD)
@XmlType(name = "BattlePassRewardsBlock")
public class BattlePassRewardsBlock {

	@XmlAttribute(name = "month", required = true)
	private int month;

	@XmlElement(name = "reward")
	private List<BattlePassRewardTemplate> rewards;

	public int getMonth() {
		return month;
	}

	public List<BattlePassRewardTemplate> getRewards() {
		return rewards != null ? rewards : Collections.emptyList();
	}
}
