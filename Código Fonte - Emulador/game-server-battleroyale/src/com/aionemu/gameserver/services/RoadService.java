package com.aionemu.gameserver.services;

import org.slf4j.Logger;
import org.slf4j.LoggerFactory;

import com.aionemu.gameserver.dataholders.DataManager;
import com.aionemu.gameserver.model.road.Road;
import com.aionemu.gameserver.model.templates.road.RoadTemplate;
import com.aionemu.gameserver.world.EnabledMapsManager;
import com.aionemu.gameserver.world.World;
import com.aionemu.gameserver.world.WorldMap;

/**
 * @author Lost Academy Team & Durak
 */
public class RoadService {

	Logger log = LoggerFactory.getLogger(RoadService.class);

	private static class SingletonHolder {

		protected static final RoadService instance = new RoadService();
	}

	public static final RoadService getInstance() {
		return SingletonHolder.instance;
	}

	private RoadService() {
		for (RoadTemplate rt : DataManager.ROAD_DATA.getRoadTemplates()) {
			if (!EnabledMapsManager.getInstance().isMapEnabled(rt.getMap()))
				continue;
			WorldMap worldMap = World.getInstance().getWorldMap(rt.getMap());
			if (worldMap == null)
				continue;
			for (Integer instanceId : worldMap.getAvailableInstanceIds()) {
				Road r = new Road(rt, instanceId);
				r.spawn();
				log.debug("Added " + r.getName() + " at m=" + r.getWorldId() + ",x=" + r.getX() + ",y=" + r.getY() + ",z=" + r.getZ() + " [" + instanceId
					+ "]");
			}
		}
	}
}
