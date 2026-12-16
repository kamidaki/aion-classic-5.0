package com.aionemu.gameserver.dataholders;

import static org.junit.jupiter.api.Assertions.*;

import java.io.File;
import java.util.HashMap;
import java.util.List;
import java.util.Map;
import java.util.Set;

import javax.xml.bind.JAXBContext;
import javax.xml.parsers.DocumentBuilderFactory;

import org.junit.jupiter.api.Test;
import org.w3c.dom.Document;
import org.w3c.dom.Element;
import org.w3c.dom.NodeList;

import com.aionemu.gameserver.model.templates.walker.RouteStep;
import com.aionemu.gameserver.model.templates.walker.WalkerTemplate;

/**
 * Regressao estrutural para Bug 3.1 (NPCs 730648/730649), Bug 5 (calibracao de altura Z em npc_walker.xml)
 * e Bug 6 (integridade de portal_loc.xml, portal_template2.xml e AI dos portais em npc_templates.xml).
 *
 * @author Lost Academy Group
 */
class PortalAndWalkerIntegrityTest {

	@Test
	void portalDialogsAndLocationsAreComplete() throws Exception {
		PortalLocData locs = (PortalLocData) JAXBContext.newInstance(PortalLocData.class).createUnmarshaller()
			.unmarshal(new File("data/static_data/portals/portal_loc.xml"));
		Portal2Data portal2 = (Portal2Data) JAXBContext.newInstance(Portal2Data.class).createUnmarshaller()
			.unmarshal(new File("data/static_data/portals/portal_template2.xml"));

		assertTrue(locs.size() > 100);
		assertTrue(portal2.size() > 100);

		int[] requiredPortalNpcs = {
			730399, 730462, 730652, 730653, 730659, 730660, 730661, 730662, 730669, 730670,
			750035, 750036, 750037, 750038, 750041,
			800967, 801125, 801126, 801129, 801130,
			801163, 801164, 801168, 801169,
			801743, 802415, 802416, 802417, 802418,
			802447, 804460, 804487, 804488
		};
		for (int npcId : requiredPortalNpcs) {
			assertTrue(portal2.isPortalNpc(npcId), "portal_template2.xml deve conter npc_id=" + npcId);
		}

		// Valida requisitos oficiais dos teleporters principais e integridade de todos os loc_ids
		Document doc = DocumentBuilderFactory.newInstance().newDocumentBuilder()
			.parse(new File("data/static_data/portals/portal_template2.xml"));
		NodeList dialogs = doc.getElementsByTagName("portal_dialog");
		Map<Integer, Element> byNpc = new HashMap<>();
		for (int i = 0; i < dialogs.getLength(); i++) {
			Element el = (Element) dialogs.item(i);
			int npcId = Integer.parseInt(el.getAttribute("npc_id"));
			byNpc.put(npcId, el);
			NodeList paths = el.getElementsByTagName("portal_path");
			for (int j = 0; j < paths.getLength(); j++) {
				Element path = (Element) paths.item(j);
				int locId = Integer.parseInt(path.getAttribute("loc_id"));
				assertNotNull(locs.getPortalLoc(locId), "loc_id ausente em portal_loc.xml: " + locId + " (npc_id=" + npcId + ")");
			}
		}

		assertPortalPath(byNpc.get(730659), "10000", "8000402", "ELYOS", "60", "5000", "27");
		assertPortalPath(byNpc.get(730660), "10000", "8000400", "ASMODIANS", "60", "5000", "27");
		assertPortalPath(byNpc.get(730661), "10000", "8000704", "ELYOS", "65", "5000", "27");
		assertPortalPath(byNpc.get(730662), "10000", "8000705", "ASMODIANS", "65", "5000", "27");
		assertPortalPath(byNpc.get(730669), "104", "4000100", "ELYOS", "25", "", "27");
		assertPortalPath(byNpc.get(730670), "104", "4000101", "ASMODIANS", "25", "", "27");
	}

	@Test
	void portalAndReturnRiftNpcTemplatesHaveExpectedAi() throws Exception {
		Set<Integer> expectedPortalDialog = Set.of(
			730399, 730652, 730653, 730659, 730660, 730661, 730662, 730669, 730670,
			750035, 750036, 750037, 750038, 750041,
			800967, 801125, 801126, 801129, 801130,
			801163, 801164, 801168, 801169,
			801743, 802415, 802416, 802417, 802418,
			802447, 804460, 804487, 804488
		);
		Set<Integer> expectedObeliskReturn = Set.of(800861, 800862, 801161, 801166);

		Document doc = DocumentBuilderFactory.newInstance().newDocumentBuilder()
			.parse(new File("data/static_data/npcs/npc_templates.xml"));
		NodeList nodes = doc.getElementsByTagName("npc_template");
		int checkedPortal = 0;
		int checkedReturn = 0;
		for (int i = 0; i < nodes.getLength(); i++) {
			Element el = (Element) nodes.item(i);
			int id = Integer.parseInt(el.getAttribute("npc_id"));
			if (expectedPortalDialog.contains(id)) {
				assertEquals("portal_dialog", el.getAttribute("ai"), "npc_id=" + id + " deve usar ai=portal_dialog");
				checkedPortal++;
			} else if (expectedObeliskReturn.contains(id)) {
				assertEquals("obelisk_return_portal", el.getAttribute("ai"), "npc_id=" + id + " deve usar ai=obelisk_return_portal");
				checkedReturn++;
			}
		}
		assertEquals(expectedPortalDialog.size(), checkedPortal);
		assertEquals(expectedObeliskReturn.size(), checkedReturn);
	}

	@Test
	void walkerRoutesAreCalibratedToRealGroundHeight() throws Exception {
		WalkerData walkers = (WalkerData) JAXBContext.newInstance(WalkerData.class).createUnmarshaller()
			.unmarshal(new File("data/static_data/npc_walker/npc_walker.xml"));
		assertTrue(walkers.size() > 8000);

		// Akeas (203722) em Sanctum Exalted Path: nao pode flutuar em 572.81 sobre a praca inferior (569.08)
		WalkerTemplate akeas = walkers.getWalkerTemplate("3C3CD5FAF7ED1319189EB402556EB4C870A55653");
		assertNotNull(akeas, "Rota de patrulha do Akeas deve existir");
		List<RouteStep> steps = akeas.getRouteSteps();
		assertEquals(39, steps.size());

		float minZ = Float.MAX_VALUE;
		float maxZ = -Float.MAX_VALUE;
		for (RouteStep step : steps) {
			minZ = Math.min(minZ, step.getZ());
			maxZ = Math.max(maxZ, step.getZ());
		}
		assertTrue(minZ >= 568.5f && minZ <= 569.3f, "Piso inferior do Akeas deve ficar em ~569.08, encontrado minZ=" + minZ);
		assertTrue(maxZ >= 572.5f && maxZ <= 573.3f, "Terraco superior do Akeas deve ficar em ~572.99, encontrado maxZ=" + maxZ);
		assertTrue(steps.getFirst().getZ() < 569.5f, "Primeiro passo do Akeas deve estar no piso inferior, nao flutuando: " + steps.getFirst().getZ());
	}

	@Test
	void introGateGuardsMatchOfficialPcapSpawns() throws Exception {
		Document lc1a = DocumentBuilderFactory.newInstance().newDocumentBuilder()
			.parse(new File("data/static_data/spawns/Npcs/110030000_Sanctum_Gate.xml"));
		Element spot730648 = findFirstSpotForNpc(lc1a, "730648");
		assertNotNull(spot730648, "Spawn do NPC 730648 deve existir em 110030000_Sanctum_Gate.xml");
		assertEquals("56", spot730648.getAttribute("h"));
		assertEquals(569.0386f, Float.parseFloat(spot730648.getAttribute("z")), 0.01f);

		Document dc1a = DocumentBuilderFactory.newInstance().newDocumentBuilder()
			.parse(new File("data/static_data/spawns/Npcs/120030000_Pandaemonium_Entrance.xml"));
		Element spot730649 = findFirstSpotForNpc(dc1a, "730649");
		assertNotNull(spot730649, "Spawn do NPC 730649 deve existir em 120030000_Pandaemonium_Entrance.xml");
		assertEquals("0", spot730649.getAttribute("h"));
		assertEquals(194.6654f, Float.parseFloat(spot730649.getAttribute("z")), 0.01f);
	}

	private static void assertPortalPath(Element portalDialog, String dialog, String locId, String race, String minLevel, String kinah, String errLevel) {
		assertNotNull(portalDialog);
		Element path = (Element) portalDialog.getElementsByTagName("portal_path").item(0);
		assertNotNull(path);
		assertEquals(dialog, path.getAttribute("dialog"));
		assertEquals(locId, path.getAttribute("loc_id"));
		assertEquals(race, path.getAttribute("race"));
		assertEquals(minLevel, path.getAttribute("min_level"));
		assertEquals(kinah, path.getAttribute("kinah"));
		assertEquals(errLevel, path.getAttribute("err_level"));
	}

	private static Element findFirstSpotForNpc(Document doc, String npcId) {
		NodeList spawns = doc.getElementsByTagName("spawn");
		for (int i = 0; i < spawns.getLength(); i++) {
			Element spawn = (Element) spawns.item(i);
			if (npcId.equals(spawn.getAttribute("npc_id"))) {
				return (Element) spawn.getElementsByTagName("spot").item(0);
			}
		}
		return null;
	}
}
