package com.aionemu.gameserver.model.templates.battle_pass;

import javax.xml.bind.annotation.XmlAccessType;
import javax.xml.bind.annotation.XmlAccessorType;
import javax.xml.bind.annotation.XmlAttribute;
import javax.xml.bind.annotation.XmlTransient;
import javax.xml.bind.annotation.XmlType;

/**
 * Standard-only Battle Pass tier reward (Levels 1..40).
 * No Premium/Unlock track exists; {@code item_id} (and optional {@code item_id2}) are delivered
 * exclusively upon reaching {@code level} through legitimate mission progression.
 *
 * @author Lost Academy Group
 */
@XmlAccessorType(XmlAccessType.FIELD)
@XmlType(name = "BattlePassRewardTemplate")
public class BattlePassRewardTemplate {

	@XmlAttribute(name = "reward_id", required = true)
	private int rewardId;

	@XmlAttribute(name = "level", required = true)
	private int level;

	@XmlAttribute(name = "item_id", required = true)
	private int itemId;

	@XmlAttribute(name = "count")
	private int count = 1;

	@XmlAttribute(name = "item_id2")
	private int itemId2 = 0;

	@XmlAttribute(name = "count2")
	private int count2 = 0;

	@XmlAttribute(name = "exclusive")
	private boolean exclusive = false;

	@XmlAttribute(name = "is_skin")
	private boolean skin = false;

	@XmlAttribute(name = "is_wings")
	private boolean wings = false;

	@XmlTransient
	private int seasonMonth;

	@XmlTransient
	private int clientSeasonId;

	public int getRewardId() { return rewardId; }
	public int getId() { return rewardId; }
	public int getLevel() { return level; }
	public int getItemId() { return itemId; }
	public int getCount() { return Math.max(0, count); }
	public int getItemId2() { return itemId2; }
	public int getCount2() { return Math.max(0, count2); }
	public boolean isExclusive() { return exclusive; }
	public boolean isSkin() { return skin; }
	public boolean isWings() { return wings; }

	public int getSeasonMonth() { return seasonMonth; }
	public void setSeasonMonth(int seasonMonth) { this.seasonMonth = seasonMonth; }

	public int getClientSeasonId() { return clientSeasonId; }
	public void setClientSeasonId(int clientSeasonId) { this.clientSeasonId = clientSeasonId; }
}
