package com.aionemu.gameserver.model.team;

/**
 * @author Lost Academy Group
 */
public interface TeamEvent {

	void handleEvent();

	boolean checkCondition();
}
