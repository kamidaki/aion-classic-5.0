package com.aionemu.gameserver.model.templates.battle_pass;

import java.util.Collections;
import java.util.List;

import javax.xml.bind.annotation.XmlAccessType;
import javax.xml.bind.annotation.XmlAccessorType;
import javax.xml.bind.annotation.XmlAttribute;
import javax.xml.bind.annotation.XmlElement;
import javax.xml.bind.annotation.XmlTransient;
import javax.xml.bind.annotation.XmlType;

/**
 * @author Lost Academy Group
 */
@XmlAccessorType(XmlAccessType.FIELD)
@XmlType(name = "BattlePassMissionTemplate")
public class BattlePassMissionTemplate {

	@XmlAttribute(name = "event_id", required = true)
	private int eventId;

	@XmlAttribute(name = "category", required = true)
	private BattleQuestType category;

	@XmlAttribute(name = "action_id", required = true)
	private int actionId;

	@XmlAttribute(name = "target")
	private int target = 1;

	@XmlAttribute(name = "exp")
	private int exp = 30;

	@XmlAttribute(name = "window_sec")
	private Integer windowSec;

	@XmlAttribute(name = "reset_on")
	private BattlePassResetTrigger resetOn;

	@XmlAttribute(name = "title_en", required = true)
	private String titleEn;

	@XmlAttribute(name = "desc_en", required = true)
	private String descEn;

	@XmlAttribute(name = "title_pt", required = true)
	private String titlePt;

	@XmlAttribute(name = "desc_pt", required = true)
	private String descPt;

	@XmlElement(name = "bind")
	private BattlePassFilterTemplate bind;

	@XmlElement(name = "sub_action")
	private List<BattlePassSubActionTemplate> subActions;

	@XmlTransient
	private int seasonMonth;

	@XmlTransient
	private int clientSeasonId;

	public int getEventId() { return eventId; }
	public BattleQuestType getCategory() { return category; }
	public int getActionId() { return actionId; }
	public int getTarget() { return Math.max(1, target); }
	public int getExp() { return Math.max(1, exp); }
	public Integer getWindowSec() { return windowSec; }
	public BattlePassResetTrigger getResetOn() { return resetOn; }
	public String getTitleEn() { return titleEn; }
	public String getDescEn() { return descEn; }
	public String getTitlePt() { return titlePt; }
	public String getDescPt() { return descPt; }
	public BattlePassFilterTemplate getBind() { return bind; }

	public List<BattlePassSubActionTemplate> getSubActions() {
		return subActions != null ? subActions : Collections.emptyList();
	}

	public int getSeasonMonth() { return seasonMonth; }
	public void setSeasonMonth(int seasonMonth) { this.seasonMonth = seasonMonth; }

	public int getClientSeasonId() { return clientSeasonId; }
	public void setClientSeasonId(int clientSeasonId) { this.clientSeasonId = clientSeasonId; }

	public int getClientPeriod() {
		return category != null ? category.getClientPeriod() : 1;
	}

	public String titleFor(String lang) {
		return "BRA".equalsIgnoreCase(lang) && titlePt != null && !titlePt.isEmpty() ? titlePt : titleEn;
	}

	public String descFor(String lang) {
		return "BRA".equalsIgnoreCase(lang) && descPt != null && !descPt.isEmpty() ? descPt : descEn;
	}
}
