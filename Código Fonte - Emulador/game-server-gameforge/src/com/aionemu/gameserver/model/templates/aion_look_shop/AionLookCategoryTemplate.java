package com.aionemu.gameserver.model.templates.aion_look_shop;

import java.util.Collections;
import java.util.EnumSet;
import java.util.Set;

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
@XmlType(name = "AionLookCategoryTemplate")
public class AionLookCategoryTemplate {

	@XmlAttribute(name = "id", required = true)
	private int id;

	@XmlAttribute(name = "code", required = true)
	private String code;

	@XmlAttribute(name = "sub_types", required = true)
	private String subTypesRaw;

	@XmlAttribute(name = "name_en", required = true)
	private String nameEn;

	@XmlAttribute(name = "name_pt", required = true)
	private String namePt;

	@XmlAttribute(name = "rotating")
	private boolean rotating = false;

	@XmlAttribute(name = "per_rotation")
	private int perRotation = 0;

	@XmlAttribute(name = "seed_salt")
	private int seedSalt = 0;

	@XmlAttribute(name = "filter_by_class")
	private boolean filterByClass = false;

	@XmlTransient
	private Set<AionLookSubType> subTypes = Collections.emptySet();

	void afterUnmarshal(Unmarshaller u, Object parent) {
		compile();
	}

	public void compile() {
		if (subTypesRaw != null && !subTypesRaw.isBlank()) {
			EnumSet<AionLookSubType> set = EnumSet.noneOf(AionLookSubType.class);
			for (String tok : subTypesRaw.split("[,\\s]+")) {
				String t = tok.trim();
				if (!t.isEmpty()) {
					set.add(AionLookSubType.fromString(t));
				}
			}
			this.subTypes = Collections.unmodifiableSet(set);
		} else {
			this.subTypes = Collections.emptySet();
		}
	}

	public int getId() { return id; }
	public String getCode() { return code; }
	public Set<AionLookSubType> getSubTypes() { return subTypes; }
	public String getNameEn() { return nameEn; }
	public String getNamePt() { return namePt; }
	public boolean isRotating() { return rotating; }
	public int getPerRotation() { return Math.max(0, perRotation); }
	public int getSeedSalt() { return seedSalt; }
	public boolean isFilterByClass() { return filterByClass; }
}
