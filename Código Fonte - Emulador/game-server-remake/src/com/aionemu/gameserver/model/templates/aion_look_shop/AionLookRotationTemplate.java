package com.aionemu.gameserver.model.templates.aion_look_shop;

import java.time.ZoneId;

import javax.xml.bind.Unmarshaller;
import javax.xml.bind.annotation.XmlAccessType;
import javax.xml.bind.annotation.XmlAccessorType;
import javax.xml.bind.annotation.XmlAttribute;
import javax.xml.bind.annotation.XmlTransient;
import javax.xml.bind.annotation.XmlType;

/**
 * @author Lost Academy Group
 */
@XmlAccessorType(XmlAccessType.FIELD)
@XmlType(name = "AionLookRotationTemplate")
public class AionLookRotationTemplate {

	@XmlAttribute(name = "hours")
	private int hours = 12;

	@XmlAttribute(name = "timezone")
	private String timezone = "America/Sao_Paulo";

	@XmlAttribute(name = "daeva_pass_exclusivity_months")
	private int daevaPassExclusivityMonths = 3;

	@XmlTransient
	private ZoneId zoneId = ZoneId.of("America/Sao_Paulo");

	void afterUnmarshal(Unmarshaller u, Object parent) {
		this.zoneId = ZoneId.of(timezone != null && !timezone.isBlank() ? timezone.trim() : "America/Sao_Paulo");
	}

	public int getHours() { return Math.max(1, hours); }
	public String getTimezone() { return timezone; }
	public ZoneId getZoneId() { return zoneId != null ? zoneId : ZoneId.of("America/Sao_Paulo"); }
	public int getDaevaPassExclusivityMonths() { return Math.max(0, daevaPassExclusivityMonths); }
}
