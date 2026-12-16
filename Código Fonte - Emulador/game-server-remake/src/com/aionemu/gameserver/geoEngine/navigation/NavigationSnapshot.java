package com.aionemu.gameserver.geoEngine.navigation;

import com.aionemu.gameserver.geoEngine.navigation.model.Graph;

/**
 * Immutable, atomically paired navigation graph and baked blocked-node cache for a single world.
 * Callers capture one snapshot per operation so graph and blocked nodes are never torn across cache eviction/reload.
 *
 * @author Lost Academy Group
 */
public record NavigationSnapshot(Graph graph, BlockedNodes blockedNodes) {
}
