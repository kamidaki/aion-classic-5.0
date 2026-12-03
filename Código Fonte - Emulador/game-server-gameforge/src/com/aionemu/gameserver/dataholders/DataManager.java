package com.aionemu.gameserver.dataholders;

import java.util.Collection;
import java.util.concurrent.CancellationException;
import java.util.concurrent.ExecutionException;
import java.util.concurrent.Future;

import org.slf4j.Logger;
import org.slf4j.LoggerFactory;

import com.aionemu.gameserver.GameServerError;
import com.aionemu.gameserver.dataholders.loadingutils.XmlDataLoader;
import com.aionemu.gameserver.model.templates.item.actions.DecomposeAction;
import com.aionemu.gameserver.model.templates.mail.Mails;
import com.aionemu.gameserver.model.templates.npc.NpcTemplate;

/**
 * @author Lost Academy Team & Durak
 */
public final class DataManager {

	private static final Logger log = LoggerFactory.getLogger(DataManager.class);
	public static AbsoluteStatsData ABSOLUTE_STATS_DATA;
	public static AIData AI_DATA;
	public static AssembledNpcsData ASSEMBLED_NPC_DATA;
	public static AssemblyItemsData ASSEMBLY_ITEM_DATA;
	public static AutoGroupData AUTO_GROUP;
	public static BaseData BASE_DATA;
	public static BattlePassData BATTLE_PASS_DATA;
	public static AionLookShopData AION_LOOK_SHOP_DATA;
	public static com.aionemu.gameserver.services.shop.CosmeticExclusivityIndex EXCLUSIVITY_INDEX =
		com.aionemu.gameserver.services.shop.CosmeticExclusivityIndex.EMPTY;
	public static BindPointData BIND_POINT_DATA;
	public static ChestData CHEST_DATA;
	public static CosmeticItemsData COSMETIC_ITEMS_DATA;
	public static CubeExpandData CUBEEXPANDER_DATA;
	public static CuringObjectsData CURING_OBJECTS_DATA;
	public static CustomDrop CUSTOM_NPC_DROP;
	public static DecomposableItemsData DECOMPOSABLE_ITEMS_DATA;
	public static EnchantData ENCHANT_DATA;
	public static EventData EVENT_DATA;
	public static FlyPathData FLY_PATH;
	public static FlyRingData FLY_RING_DATA;
	public static FlyLootData FLY_LOOT_DATA;
	public static GuideHtmlData GUIDE_HTML_DATA;
	public static ItemData ITEM_DATA;
	public static ItemRandomBonusData ITEM_RANDOM_BONUSES;
	public static ItemSetData ITEM_SET_DATA;
	public static NpcData NPC_DATA;
	public static GatherableData GATHERABLE_DATA;
	public static GlobalDropData GLOBAL_DROP_DATA;
	public static GlobalNpcExclusionData GLOBAL_EXCLUSION_DATA;
	public static GoodsListData GOODSLIST_DATA;
	public static HotspotData HOTSPOT_DATA;
	public static InstanceBuffData INSTANCE_BUFF_DATA;
	public static InstanceCooltimeData INSTANCE_COOLTIME_DATA;
	public static InstanceExitData INSTANCE_EXIT_DATA;
	public static ItemGroupsData ITEM_GROUPS_DATA;
	public static ItemPurificationData ITEM_PURIFICATION_DATA;
	public static OptionClearData OPTION_CLEAR_DATA;
	public static ClassicItemSystemsData CLASSIC_ITEM_SYSTEMS_DATA;
	public static SielAnvilData SIEL_ANVIL_DATA;
	public static SielHammerData SIEL_HAMMER_DATA;
	public static GlobalTradeData GLOBAL_TRADE_DATA;
	public static ItemComposeData ITEM_COMPOSE_DATA;
	public static ItemSkillSetData ITEM_SKILL_SET_DATA;
	public static EnchantSynergyData ENCHANT_SYNERGY_DATA;
	public static CombatPowerRankBuffData COMBAT_POWER_RANK_BUFF_DATA;
	public static ItemUpgradeData ITEM_UPGRADE_DATA;
	public static LegionSettingsData LEGION_SETTINGS_DATA;
	public static LegionDonationData LEGION_DONATION_DATA;
	public static LegionCraftData LEGION_CRAFT_DATA;
	public static LegionMissionData LEGION_MISSION_DATA;
	public static LegionGrowthData LEGION_GROWTH_DATA;
	public static MorosData MOROS_DATA;
	public static StorybookData STORYBOOK_DATA;
	public static ItemRestrictionCleanupData ITEM_CLEAN_UP;
	public static Mails SYSTEM_MAIL_TEMPLATES;
	public static MapWeatherData MAP_WEATHER_DATA;
	public static MaterialData MATERIAL_DATA;
	public static MotionData MOTION_DATA;
	public static MultiReturnItemData MULTIRETURN_DATA;
	public static NpcFactionsData NPC_FACTIONS_DATA;
	public static NpcShoutData NPC_SHOUT_DATA;
	public static NpcSkillData NPC_SKILL_DATA;
	public static PanelSkillsData PANEL_SKILL_DATA;
	public static PetData PET_DATA;
	public static PetBuffsData PET_BUFFS_DATA;
	public static PetDopingData PET_DOPING_DATA;
	public static PetFeedData PET_FEED_DATA;
	public static PetSkillData PET_SKILL_DATA;
	public static PlayerExperienceTable PLAYER_EXPERIENCE_TABLE;
	public static PlayerInitialData PLAYER_INITIAL_DATA;
	public static Portal2Data PORTAL2_DATA;
	public static PortalLocData PORTAL_LOC_DATA;
	public static QuestsData QUEST_DATA;
	public static RecipeData RECIPE_DATA;
	public static RiftData RIFT_DATA;
	public static RoadData ROAD_DATA;
	public static ShieldData SHIELD_DATA;
	public static CampWorldStateData CAMP_WORLD_STATE_DATA;
	public static SiegeLocationData SIEGE_LOCATION_DATA;
	public static SkillBoosterData SKILL_BOOSTER_DATA;
	public static SkillChargeData SKILL_CHARGE_DATA;
	public static SkillData SKILL_DATA;
	public static SkillTreeData SKILL_TREE_DATA;
	public static SpawnsData SPAWNS_DATA;
	public static StaticDoorData STATICDOOR_DATA;
	public static TeleLocationData TELELOCATION_DATA;
	public static TeleporterData TELEPORTER_DATA;
	public static TitleData TITLE_DATA;
	public static TradeListData TRADE_LIST_DATA;
	public static TribeRelationsData TRIBE_RELATIONS_DATA;
	public static VortexData VORTEX_DATA;
	public static WalkerData WALKER_DATA;
	public static WalkerVersionsData WALKER_VERSIONS_DATA;
	public static WarehouseExpandData WAREHOUSEEXPANDER_DATA;
	public static WindstreamData WINDSTREAM_DATA;
	public static WorldMapsData WORLD_MAPS_DATA;
	public static WorldRaidData WORLD_RAID_DATA;
	public static XMLQuests XML_QUESTS;
	public static ZoneData ZONE_DATA;
	public static SkillAliasLocationData SKILL_ALIAS_LOCATION_DATA;
	public static SignetDataTemplates SIGNET_DATA_TEMPLATES;
	public static RankingBadgeData RANKING_BADGE_DATA;
	public static LegionBuffData LEGION_BUFF_DATA;
	public static LoginEventData LOGIN_EVENT_DATA;
	private static Future<?> xmlValidationTask;

	/**
	 * Constructor creating <tt>DataManager</tt> instance.<br>
	 * NOTICE: calling constructor implies loading whole data from /data/static_data immediately
	 */
	public static DataManager getInstance() {
		return SingletonHolder.instance;
	}

	private DataManager() {
		long start = System.currentTimeMillis();
		StaticData data = XmlDataLoader.loadStaticData();
		NPC_DATA = data.npcData;
		CUSTOM_NPC_DROP = data.customNpcDrop;
		WORLD_MAPS_DATA = data.worldMapsData;
		MATERIAL_DATA = data.materiaData;
		MAP_WEATHER_DATA = data.mapWeatherData;
		PLAYER_EXPERIENCE_TABLE = data.playerExperienceTable;
		ABSOLUTE_STATS_DATA = data.absoluteStatsData;
		ITEM_CLEAN_UP = data.itemCleanup;
		ITEM_DATA = data.itemData;
		ITEM_RANDOM_BONUSES = data.itemRandomBonuses;
		NPC_SHOUT_DATA = data.npcShoutData;
		GATHERABLE_DATA = data.gatherableData;
		PLAYER_INITIAL_DATA = data.playerInitialData;
		SKILL_DATA = data.skillData;
		SKILL_BOOSTER_DATA = data.skillBoosterData != null ? data.skillBoosterData : new SkillBoosterData();
		SKILL_CHARGE_DATA = data.skillChargeData;
		MOTION_DATA = data.motionData;
		SKILL_TREE_DATA = data.skillTreeData;
		TITLE_DATA = data.titleData;
		TRADE_LIST_DATA = data.tradeListData;
		TELEPORTER_DATA = data.teleporterData;
		TELELOCATION_DATA = data.teleLocationData;
		CUBEEXPANDER_DATA = data.cubeExpandData;
		WAREHOUSEEXPANDER_DATA = data.warehouseExpandData;
		BIND_POINT_DATA = data.bindPointData;
		QUEST_DATA = data.questData;
		XML_QUESTS = data.questsScriptData;
		ZONE_DATA = data.zoneData;
		WALKER_DATA = data.walkerData;
		WALKER_VERSIONS_DATA = data.walkerVersionsData;
		GOODSLIST_DATA = data.goodsListData;
		TRIBE_RELATIONS_DATA = data.tribeRelationsData;
		RECIPE_DATA = data.recipeData;
		CHEST_DATA = data.chestData;
		STATICDOOR_DATA = data.staticDoorData;
		ITEM_SET_DATA = data.itemSetData;
		NPC_FACTIONS_DATA = data.npcFactionsData;
		NPC_SKILL_DATA = data.npcSkillData;
		PET_SKILL_DATA = data.petSkillData;
		CAMP_WORLD_STATE_DATA = data.campWorldStateData;
		SIEGE_LOCATION_DATA = data.siegeLocationData;
		VORTEX_DATA = data.vortexData;
		RIFT_DATA = data.riftData;
		BASE_DATA = data.baseData;
		FLY_RING_DATA = data.flyRingData;
		FLY_LOOT_DATA = data.flyLootData;
		SHIELD_DATA = data.shieldData;
		PET_DATA = data.petData;
		PET_FEED_DATA = data.petFeedData;
		PET_DOPING_DATA = data.petDopingData;
		PET_BUFFS_DATA = data.petBuffsData;
		GUIDE_HTML_DATA = data.guideData;
		ROAD_DATA = data.roadData;
		INSTANCE_COOLTIME_DATA = data.instanceCooltimeData;
		DECOMPOSABLE_ITEMS_DATA = data.decomposableItemsData;
		AI_DATA = data.aiData;
		FLY_PATH = data.flyPath;
		WINDSTREAM_DATA = data.windstreamsData;
		BATTLE_PASS_DATA = data.battlePassData;
		AION_LOOK_SHOP_DATA = data.aionLookShopData;
		ASSEMBLED_NPC_DATA = data.assembledNpcData;
		COSMETIC_ITEMS_DATA = data.cosmeticItemsData;
		SPAWNS_DATA = data.spawnsData;
		ITEM_GROUPS_DATA = data.itemGroupsData;
		ASSEMBLY_ITEM_DATA = data.assemblyItemData;
		AUTO_GROUP = data.autoGroupData;
		EVENT_DATA = data.eventData;
		PANEL_SKILL_DATA = data.panelSkillsData;
		INSTANCE_BUFF_DATA = data.instanceBuffData;
		INSTANCE_EXIT_DATA = data.instanceExitData;
		PORTAL_LOC_DATA = data.portalLocData;
		PORTAL2_DATA = data.portalTemplate2;
		CURING_OBJECTS_DATA = data.curingObjectsData;
		SYSTEM_MAIL_TEMPLATES = data.systemMailTemplates;
		ENCHANT_DATA = data.enchantData;
		GLOBAL_DROP_DATA = data.globalDropData;
		GLOBAL_EXCLUSION_DATA = data.globalExclusionData;
		MULTIRETURN_DATA = data.multiReturnItem;
		HOTSPOT_DATA = data.hotspotData;
		ITEM_PURIFICATION_DATA = data.itemPurificationData;
		OPTION_CLEAR_DATA = data.optionClearData;
		CLASSIC_ITEM_SYSTEMS_DATA = data.classicItemSystemsData;
		SIEL_ANVIL_DATA = data.sielAnvilData;
		SIEL_HAMMER_DATA = data.sielHammerData;
		GLOBAL_TRADE_DATA = data.globalTradeData;
		ITEM_COMPOSE_DATA = data.itemComposeData;
		ITEM_SKILL_SET_DATA = data.itemSkillSetData != null ? data.itemSkillSetData : new ItemSkillSetData();
		ENCHANT_SYNERGY_DATA = data.enchantSynergyData != null ? data.enchantSynergyData : new EnchantSynergyData();
		COMBAT_POWER_RANK_BUFF_DATA = data.combatPowerRankBuffData != null ? data.combatPowerRankBuffData : new CombatPowerRankBuffData();
		RANKING_BADGE_DATA = data.rankingBadgeData != null ? data.rankingBadgeData : new RankingBadgeData();
		ITEM_UPGRADE_DATA = data.itemUpgradeData;
		LEGION_SETTINGS_DATA = data.legionSettingsData;
		LEGION_DONATION_DATA = data.legionDonationData;
		LEGION_CRAFT_DATA = data.legionCraftData;
		LEGION_MISSION_DATA = data.legionMissionData;
		LEGION_GROWTH_DATA = data.legionGrowthData;
		LEGION_BUFF_DATA = data.legionBuffData != null ? data.legionBuffData : new LegionBuffData();
		LOGIN_EVENT_DATA = data.loginEventData != null ? data.loginEventData : new LoginEventData();
		MOROS_DATA = data.morosData;
		STORYBOOK_DATA = data.storybookData;
		WORLD_RAID_DATA = data.worldRaidData;
		SKILL_ALIAS_LOCATION_DATA = data.skillAliasLocationData;
		SIGNET_DATA_TEMPLATES = data.signetDataTemplates;
		xmlValidationTask = data.getValidationTask();
		data.waitForAfterUnmarshalTasksToFinish();

		// subsequent data processing (must be called after initializing DataManager fields)
		ITEM_DATA.cleanup();
		if (BATTLE_PASS_DATA != null) {
			BATTLE_PASS_DATA.linkAndValidate(ITEM_DATA);
		}
		if (AION_LOOK_SHOP_DATA != null) {
			AION_LOOK_SHOP_DATA.linkAndValidate(ITEM_DATA);
		}
		int exclMonths = (AION_LOOK_SHOP_DATA != null && AION_LOOK_SHOP_DATA.getRotation() != null)
			? AION_LOOK_SHOP_DATA.getRotation().getDaevaPassExclusivityMonths()
			: (BATTLE_PASS_DATA != null ? BATTLE_PASS_DATA.getPolicy().getExclusivityMonths() : 3);
		EXCLUSIVITY_INDEX = com.aionemu.gameserver.services.shop.CosmeticExclusivityIndex.build(BATTLE_PASS_DATA, exclMonths);
		Collection<NpcTemplate> npcTemplates = NPC_DATA.getNpcData();
		GLOBAL_DROP_DATA.processRules(npcTemplates);
		TRADE_LIST_DATA.validateBuyLists(npcTemplates);
		SKILL_DATA.validateMotions();
		DecomposeAction.validateRandomItemIds();

		long time = System.currentTimeMillis() - start;
		log.info("##### [Static Data loaded in " + String.format("%.1f", time / 1000f) + " seconds] #####");
	}

	public static void waitForValidationToFinishAndShutdownOnFail() {
		if (xmlValidationTask == null)
			return;
		try {
			xmlValidationTask.get();
		} catch (InterruptedException | CancellationException ignored) {
		} catch (ExecutionException e) {
			throw e.getCause() instanceof Error ? (Error) e.getCause() : new GameServerError(e.getCause());
		} finally {
			xmlValidationTask = null;
		}
	}

	private static class SingletonHolder {

		protected static final DataManager instance = new DataManager();
	}

}
