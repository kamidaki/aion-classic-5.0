package com.aionemu.gameserver.model.team;

/**
 * @author Lost Academy Group
 */
public interface TeamMember<M> {

	int getObjectId();

	String getName();

	M getObject();
}
