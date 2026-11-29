package com.aionemu.gameserver.instance;

import java.util.HashMap;
import java.util.Map;

import org.slf4j.Logger;
import org.slf4j.LoggerFactory;

import com.aionemu.gameserver.instance.handlers.GeneralInstanceHandler;
import com.aionemu.gameserver.instance.handlers.InstanceHandler;
import com.aionemu.gameserver.instance.handlers.InstanceID;
import com.aionemu.gameserver.model.GameEngine;
import com.aionemu.gameserver.world.WorldMapInstance;

/**
 * Generic map instance handler registry preserved for future Battle Royale match instances.
 * Conventional Aion dungeon/PvE instance handlers under data/handlers/instance were removed.
 *
 * @author Lost Academy Team & Durak
 */
public class InstanceEngine implements GameEngine {

	private static final Logger log = LoggerFactory.getLogger(InstanceEngine.class);
	private final Map<Integer, Class<? extends InstanceHandler>> instanceHandlers = new HashMap<>();

	@Override
	public void init() {
		log.info("Instance engine initialized with {} registered instance handlers.", instanceHandlers.size());
	}

	public InstanceHandler getNewInstanceHandler(WorldMapInstance instance) {
		Class<? extends InstanceHandler> handlerClass = instanceHandlers.get(instance.getMapId());
		InstanceHandler instanceHandler = null;
		if (handlerClass != null) {
			try {
				instanceHandler = handlerClass.getDeclaredConstructor(WorldMapInstance.class).newInstance(instance);
			} catch (Exception ex) {
				log.warn("Can't instantiate instance handler for map " + instance.getMapId() + " (instanceId: " + instance.getInstanceId() + ')', ex);
			}
		}

		return instanceHandler != null ? instanceHandler : new GeneralInstanceHandler(instance);
	}

	public final void addInstanceHandlerClass(Class<? extends InstanceHandler> handler) {
		InstanceID idAnnotation = handler.getAnnotation(InstanceID.class);
		if (idAnnotation != null) {
			instanceHandlers.put(idAnnotation.value(), handler);
		}
	}

	public static InstanceEngine getInstance() {
		return SingletonHolder.instance;
	}

	private static class SingletonHolder {

		protected static final InstanceEngine instance = new InstanceEngine();
	}
}
