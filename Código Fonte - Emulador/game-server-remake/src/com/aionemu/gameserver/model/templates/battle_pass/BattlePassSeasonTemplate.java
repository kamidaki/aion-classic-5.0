package com.aionemu.gameserver.model.templates.battle_pass;

import javax.xml.bind.annotation.XmlAccessType;
import javax.xml.bind.annotation.XmlAccessorType;
import javax.xml.bind.annotation.XmlAttribute;
import javax.xml.bind.annotation.XmlType;

/**
 * @author Lost Academy Group
 */
@XmlAccessorType(XmlAccessType.FIELD)
@XmlType(name = "BattlePassSeasonTemplate")
public class BattlePassSeasonTemplate {

	@XmlAttribute(name = "month", required = true)
	private int month;

	@XmlAttribute(name = "client_season_id", required = true)
	private int clientSeasonId;

	@XmlAttribute(name = "name_en", required = true)
	private String nameEn;

	@XmlAttribute(name = "name_pt", required = true)
	private String namePt;

	@XmlAttribute(name = "theme_en", required = true)
	private String themeEn;

	@XmlAttribute(name = "theme_pt", required = true)
	private String themePt;

	@XmlAttribute(name = "category")
	private BattlePassCategory category = BattlePassCategory.STANDARD;

	@XmlAttribute(name = "min_level")
	private int minLevel = 1;

	@XmlAttribute(name = "max_level")
	private int maxLevel = 40;

	public int getMonth() { return month; }
	public int getClientSeasonId() { return clientSeasonId; }
	public int getId() { return clientSeasonId; }
	public String getNameEn() { return nameEn; }
	public String getNamePt() { return namePt; }
	public String getThemeEn() { return themeEn; }
	public String getThemePt() { return themePt; }
	public BattlePassCategory getCategory() { return category != null ? category : BattlePassCategory.STANDARD; }
	public int getMinLevel() { return Math.max(1, minLevel); }
	public int getMaxLevel() { return Math.max(1, maxLevel); }

	public String nameFor(String lang) {
		return "BRA".equalsIgnoreCase(lang) && namePt != null && !namePt.isEmpty() ? namePt : nameEn;
	}

	public String themeFor(String lang) {
		return "BRA".equalsIgnoreCase(lang) && themePt != null && !themePt.isEmpty() ? themePt : themeEn;
	}
}
