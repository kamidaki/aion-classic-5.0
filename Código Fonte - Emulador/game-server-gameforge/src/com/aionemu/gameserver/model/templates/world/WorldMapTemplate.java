package com.aionemu.gameserver.model.templates.world;

import java.util.List;

import javax.xml.bind.Unmarshaller;
import javax.xml.bind.annotation.XmlAccessType;
import javax.xml.bind.annotation.XmlAccessorType;
import javax.xml.bind.annotation.XmlAttribute;
import javax.xml.bind.annotation.XmlElement;
import javax.xml.bind.annotation.XmlRootElement;
import javax.xml.bind.annotation.XmlTransient;

import com.aionemu.gameserver.configs.main.WorldConfig;
import com.aionemu.gameserver.world.WorldDropType;
import com.aionemu.gameserver.world.WorldType;
import com.aionemu.gameserver.world.zone.ZoneAttributes;

/**
 * @author Lost Academy Team & Durak
 */
@XmlRootElement(name = "map")
@XmlAccessorType(XmlAccessType.NONE)
public class WorldMapTemplate {

	@XmlAttribute(name = "name_en")
	private String nameEn = "";

	@XmlAttribute(name = "name_pt")
	private String namePt = "";

	@Deprecated
	@XmlAttribute(name = "name")
	private String name = "";

	@XmlAttribute(name = "cName")
	private String cName = "";

	@XmlAttribute(name = "id", required = true)
	private int mapId;

	@XmlAttribute(name = "twin_count")
	private int twinCount;

	@XmlAttribute(name = "beginner_twin_count")
	private int beginnerTwinCount;

	@XmlAttribute(name = "max_user")
	private int maxUser;

	@XmlAttribute(name = "prison")
	private boolean prison = false;

	@XmlAttribute(name = "instance")
	private boolean instance = false;

	@XmlAttribute(name = "death_level", required = true)
	private int deathlevel = 0;

	@XmlAttribute(name = "water_level", required = true)
	// TODO: Move to Zone
	private int waterlevel = 16;

	@XmlAttribute(name = "world_type")
	private WorldType worldType = WorldType.NONE;

	@XmlAttribute(name = "world_size")
	private int worldSize;

	@XmlAttribute(name = "drop_type")
	private WorldDropType dropWorldType = WorldDropType.NONE;

	@XmlElement(name = "ai_info")
	private AiInfo aiInfo = AiInfo.DEFAULT;

	@XmlElement(name = "resurrect_point")
	private List<WorldResurrectPoint> resurrectPoints;

	@XmlAttribute(name = "except_buff")
	private boolean exceptBuff = false;

	@XmlAttribute(name = "flags")
	private List<ZoneAttributes> flagValues;

	@XmlAttribute(name = "pve_attack_ratio")
	private int pveAttackRatio = 0;

	@XmlAttribute(name = "pve_defend_ratio")
	private int pveDefendRatio = 0;


	@XmlTransient
	private int flags;

	public String getNamePt() {
		if (namePt != null && !namePt.isEmpty()) {
			return namePt;
		}
		if (name != null && !name.isEmpty()) {
			return name;
		}
		return nameEn != null ? nameEn : "";
	}

	public String getName() {
		return getNamePt();
	}

	public String getNameEn() {
		if (nameEn != null && !nameEn.isEmpty()) {
			return nameEn;
		}
		if (name != null && !name.isEmpty()) {
			return name;
		}
		return namePt != null ? namePt : "";
	}

	public String getName(boolean english) {
		return english ? getNameEn() : getNamePt();
	}

	public String getName(com.aionemu.gameserver.model.gameobjects.player.Player viewer) {
		return getName(viewer == null || viewer.isEnglishClient());
	}

	public String getCName() {
		return cName;
	}

	public int getMapId() {
		return mapId;
	}

	public int getTwinCount() {
		if (WorldConfig.WORLD_MAX_TWINS_USUAL == 0)
			return twinCount;
		return Math.min(WorldConfig.WORLD_MAX_TWINS_USUAL, twinCount);
	}

	public int getBeginnerTwinCount() {
		if (WorldConfig.WORLD_MAX_TWINS_BEGINNER == 0)
			return beginnerTwinCount;
		else if (WorldConfig.WORLD_MAX_TWINS_BEGINNER == -1) // disabled
			return 0;
		return Math.min(WorldConfig.WORLD_MAX_TWINS_BEGINNER, beginnerTwinCount);
	}

	public int getMaxUser() {
		return maxUser;
	}

	public boolean isPrison() {
		return prison;
	}

	public boolean isInstance() {
		return instance;
	}

	public int getWaterLevel() {
		return waterlevel;
	}

	public int getDeathLevel() {
		return deathlevel;
	}

	public WorldType getWorldType() {
		return worldType;
	}

	public int getWorldSize() {
		return worldSize;
	}

	public WorldDropType getWorldDropType() {
		return dropWorldType;
	}

	/* Default zone attributes for the map */

	public boolean isFly() {
		if (com.aionemu.gameserver.services.FlightRestrictionService.isMapRestricted(mapId)) {
			return false;
		}
		if (com.aionemu.gameserver.configs.main.CustomConfig.FREE_FLY_EVERYWHERE) {
			return true;
		}
		return (flags & ZoneAttributes.FLY.getId()) != 0;
	}

	public boolean canGlide() {
		if (com.aionemu.gameserver.services.FlightRestrictionService.isMapGlidingRestricted(mapId)) {
			return false;
		}
		if (com.aionemu.gameserver.configs.main.CustomConfig.FREE_FLY_EVERYWHERE) {
			return true;
		}
		return (flags & ZoneAttributes.GLIDE.getId()) != 0;
	}

	public boolean canPutKisk() {
		return (flags & ZoneAttributes.BIND.getId()) != 0;
	}

	public boolean canRecall() {
		return (flags & ZoneAttributes.RECALL.getId()) != 0;
	}

	public boolean isPvpAllowed() {
		return (flags & ZoneAttributes.PVP_ENABLED.getId()) != 0;
	}

	public boolean isSameRaceDuelsAllowed() {
		return (flags & ZoneAttributes.DUEL_SAME_RACE_ENABLED.getId()) != 0;
	}

	public boolean isOtherRaceDuelsAllowed() {
		return (flags & ZoneAttributes.DUEL_OTHER_RACE_ENABLED.getId()) != 0;
	}

	public boolean canReturnToBattle() {
		return (flags & ZoneAttributes.NO_RETURN_BATTLE.getId()) != 0;
	}

	public int getFlags() {
		return flags;
	}

	public int getPvEAttackRatio() {
		return pveAttackRatio;
	}

	public int getPvEDefendRatio() {
		return pveDefendRatio;
	}

	void afterUnmarshal(Unmarshaller u, Object parent) {
		flags = ZoneAttributes.fromList(flagValues);
	}

	/**
	 * @return the exceptBuff
	 */
	public boolean isExceptBuff() {
		return exceptBuff;
	}

	public AiInfo getAiInfo() {
		return aiInfo;
	}

	/**
	 * @return ponto fixo de ressurreição deste mapa para a raça, ou null quando o mapa não tem (revive vai para o bind do jogador)
	 */
	public WorldResurrectPoint getResurrectPoint(com.aionemu.gameserver.model.Race race) {
		if (resurrectPoints != null)
			for (WorldResurrectPoint point : resurrectPoints)
				if (point.getRace() == race)
					return point;
		return null;
	}

}
