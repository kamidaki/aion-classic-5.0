package com.aionemu.gameserver.model.templates.npc;

import java.util.List;

import javax.xml.bind.Unmarshaller;
import javax.xml.bind.annotation.*;

import com.aionemu.gameserver.model.Race;
import com.aionemu.gameserver.model.TribeClass;
import com.aionemu.gameserver.model.gameobjects.CreatureTemplate;
import com.aionemu.gameserver.model.items.NpcEquippedGear;
import com.aionemu.gameserver.model.templates.BoundRadius;
import com.aionemu.gameserver.model.templates.stats.KiskStatsTemplate;
import com.aionemu.gameserver.model.templates.stats.StatsTemplate;

/**
 * @author Lost Academy Team & Durak
 */
@XmlAccessorType(XmlAccessType.NONE)
@XmlRootElement(name = "npc_template")
public class NpcTemplate extends CreatureTemplate {

	private int npcId;

	@XmlAttribute(name = "level", required = true)
	private byte level;

	@XmlAttribute(name = "name_id", required = true)
	private int nameId;

	@XmlAttribute(name = "title_id")
	private int titleId;

	@XmlAttribute(name = "name_en")
	private String nameEn;

	@XmlAttribute(name = "name_pt")
	private String namePt;

	@Deprecated
	@XmlAttribute(name = "name")
	private String name;

	@XmlAttribute(name = "group_drop")
	private GroupDropType groupDrop;

	@XmlAttribute(name = "height")
	private float height = 1;

	@XmlElement(name = "stats")
	private StatsTemplate statsTemplate;

	@XmlElement(name = "equipment")
	private NpcEquippedGear equipment;

	@XmlElement(name = "kisk_stats")
	private KiskStatsTemplate kiskStatsTemplate;

	/** Velocidade do projétil do ataque básico (m/s), do <ammo_speed> do cliente; 0 = corpo a corpo. */
	@XmlAttribute(name = "ammo_speed")
	private int ammoSpeed = 0;

	/**
	 * Hitpoint (ms) das animações de ataque básico do modelo (cattack_<arma>_001/_002/_003 do AnimationMarkers do cliente), separados por
	 * vírgula. O S_ATTACK oficial manda a animação no campo de mão (0, 1, 2) e o hitpoint dela no campo de tempo.
	 */
	@XmlAttribute(name = "attack_anims")
	private String attackAnimsRaw;

	@XmlTransient
	private int[] attackAnims = new int[0];

	@XmlAttribute(name = "rank")
	private NpcRank rank;

	@XmlAttribute(name = "rating")
	private NpcRating rating;

	@XmlAttribute(name = "srange")
	private int aggrorange;

	@XmlAttribute(name = "sangle")
	private int aggroAngle = 360;

	@XmlAttribute(name = "arange")
	private int attackRange;

	@XmlAttribute(name = "attack_speed")
	private int attackSpeed = 2000;

	@XmlAttribute(name = "cast_speed")
	private int castSpeed = 1000;

	@XmlAttribute(name = "cancel_level")
	private int cancelLevel = 100;

	@XmlAttribute(name = "flag_type")
	private int flagType;

	@XmlAttribute(name = "war_flag")
	private int warFlagGroupId;

	/*
	 * @XmlAttribute(name = "item_upgrade") private int itemUpgrade;
	 */

	@XmlAttribute(name = "hpgauge")
	private int hpGauge;

	@XmlAttribute(name = "tribe")
	private TribeClass tribe;

	@XmlAttribute(name = "ai")
	private String ai;

	@XmlAttribute
	private Race race = Race.NONE;

	@XmlAttribute
	private int state;

	@XmlAttribute
	private boolean floatcorpse;

	@XmlElement(name = "bound_radius")
	private BoundRadius boundRadius;

	@XmlAttribute(name = "type")
	private NpcTemplateType npcTemplateType;

	@XmlAttribute(name = "abyss_type")
	private AbyssNpcType abyssNpcType;

	@XmlElement(name = "talk_info")
	private TalkInfo talkInfo;

	@XmlElement(name = "massive_loot")
	private MassiveLoot massiveLoot;

	protected void afterUnmarshal(Unmarshaller u, Object parent) {
		if (level > 1 && !"noaction".equals(ai) && getAbyssNpcType().equals(AbyssNpcType.TELEPORTER)) // TODO: reparse npc_template
			ai = "siege_teleporter";
		if (ai != null)
			ai = ai.intern();
		if (attackAnimsRaw != null && !attackAnimsRaw.isBlank()) {
			String[] v = attackAnimsRaw.split(",");
			attackAnims = new int[v.length];
			for (int i = 0; i < v.length; i++)
				attackAnims[i] = Integer.parseInt(v[i].trim());
			attackAnimsRaw = null;
		}
	}

	/** Hitpoints (ms) das animações de ataque básico; vazio quando o modelo não tem marcadores. */
	public int[] getAttackAnims() {
		return attackAnims;
	}

	public int getAmmoSpeed() {
		return ammoSpeed;
	}

	@Override
	public int getTemplateId() {
		return npcId;
	}

	@Override
	public int getL10nId() {
		return nameId;
	}

	public int getTitleId() {
		return titleId;
	}

	@Override
	public String getNamePt() {
		if (namePt != null && !namePt.isEmpty()) {
			return namePt;
		}
		if (name != null && !name.isEmpty()) {
			return name;
		}
		return nameEn == null ? "" : nameEn;
	}

	@Override
	public String getName() {
		return getNamePt();
	}

	@Override
	public String getNameEn() {
		if (nameEn != null && !nameEn.isEmpty()) {
			return nameEn;
		}
		if (name != null && !name.isEmpty()) {
			return name;
		}
		return namePt == null ? "" : namePt;
	}

	public float getHeight() {
		return height;
	}

	public NpcEquippedGear getEquipment() {
		return equipment;
	}

	public byte getLevel() {
		return level;
	}

	public StatsTemplate getStatsTemplate() {
		return statsTemplate;
	}

	public KiskStatsTemplate getKiskStatsTemplate() {
		return kiskStatsTemplate;
	}

	public TribeClass getTribe() {
		return tribe;
	}

	@Override
	public String getAiName() {
		return ai;
	}

	@Override
	public String toString() {
		return "Npc Template id: " + npcId + " name: " + name;
	}

	@XmlID
	@XmlAttribute(name = "npc_id", required = true)
	private void setXmlUid(String uid) {
		/*
		 * This method is used only by JAXB unmarshaller. I couldn't set annotations at field, because ID must be a string.
		 */
		npcId = Integer.parseInt(uid);
	}

	public final NpcRank getRank() {
		return rank;
	}

	public final NpcRating getRating() {
		return rating;
	}

	public int getAggroRange() {
		return aggrorange;
	}

	public int getAggroAngle() {
		return aggroAngle;
	}

	public int getMinimumShoutRange() {
		if (aggrorange < 10)
			return 10;
		return aggrorange;
	}

	public int getAttackRange() {
		return attackRange;
	}

	public int getCancelLevel() {
		return cancelLevel;
	}

	public int getCastSpeed() {
		return castSpeed;
	}

	public int getAttackSpeed() {
		return attackSpeed;
	}

	public int getFlagType() {
		return flagType;
	}

	public int getWarFlag() {
		return warFlagGroupId;
	}

	/*
	 * public int getItemUpgrade() { return itemUpgrade; }
	 */

	public int getHpGauge() {
		return hpGauge;
	}

	public Race getRace() {
		return race;
	}

	public int getState() {
		return state;
	}

	@Override
	public BoundRadius getBoundRadius() {
		// TODO all npcs should have BR in xml
		return boundRadius != null ? boundRadius : super.getBoundRadius();
	}

	public NpcTemplateType getNpcTemplateType() {
		return npcTemplateType != null ? npcTemplateType : NpcTemplateType.NONE;
	}

	public AbyssNpcType getAbyssNpcType() {
		return abyssNpcType != null ? abyssNpcType : AbyssNpcType.NONE;
	}

	public final int getTalkDistance() {
		return talkInfo == null ? 2 : talkInfo.getDistance();
	}

	public int getTalkDelay() {
		return talkInfo == null ? 0 : talkInfo.getDelay();
	}

	public List<Integer> getFuncDialogIds() {
		return talkInfo == null ? null : talkInfo.getFuncDialogIds();
	}

	/**
	 * @param action
	 * @return True if the npc supports this function/action.
	 */
	public boolean supportsAction(int dialogActionId) {
		List<Integer> dialogIds = getFuncDialogIds();
		return dialogIds != null && dialogIds.contains(dialogActionId);
	}

	public int getMassiveLootCount() {
		return massiveLoot.getMLootCount();
	}

	public int getMassiveLootItem() {
		return massiveLoot.getMLootItem();
	}

	public int getMassiveLootMinLevel() {
		return massiveLoot.getMLootMinLevel();
	}

	public int getMassiveLootMaxLevel() {
		return massiveLoot.getMLootMaxLevel();
	}

	/**
	 * @return if no data is present for the talk
	 */
	public boolean canInteract() {
		return talkInfo != null;
	}

	/**
	 * @return the hasDialog
	 */
	public boolean isDialogNpc() {
		return talkInfo != null && talkInfo.isDialogNpc();
	}

	public TalkInfo getTalkInfo() {
		return talkInfo;
	}

	public MassiveLoot getMassiveLoot() {
		return massiveLoot;
	}

	/**
	 * @return the floatcorpse
	 */
	public boolean isFloatCorpse() {
		return floatcorpse;
	}

	public GroupDropType getGroupDrop() {
		return groupDrop;
	}
}
