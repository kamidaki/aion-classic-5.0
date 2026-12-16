package com.aionemu.gameserver.geoEngine.navigation.model;

/**
 * Resolves TERRAIN-kind cells' height once at load time
 *
 * @author Lost Academy Group
 */
public interface TerrainHeightResolver {
	float heightAt(float x, float y);
}
