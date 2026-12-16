package quest.ascension;

import static com.aionemu.gameserver.model.DialogAction.*;

import com.aionemu.gameserver.model.PlayerClass;
import com.aionemu.gameserver.model.Race;
import com.aionemu.gameserver.model.gameobjects.player.Player;
import com.aionemu.gameserver.questEngine.handlers.AbstractQuestHandler;
import com.aionemu.gameserver.questEngine.model.QuestEnv;
import com.aionemu.gameserver.questEngine.model.QuestState;
import com.aionemu.gameserver.questEngine.model.QuestStatus;
import com.aionemu.gameserver.services.ClassChangeService;
import com.aionemu.gameserver.services.QuestService;

/**
 * Quest ID: 2010
 * Title: Ascend
 * Zone: Sub-Class Selection (Asmodians)
 *
 * @author Lost Academy Group
 */
public class _2010Ascend extends AbstractQuestHandler {

	public _2010Ascend() {
		super(2010);
	}

	@Override
	public void register() {
		qe.registerOnLevelChanged(questId);
		qe.registerOnEnterWorld(questId);
	}

	@Override
	public boolean onDialogEvent(QuestEnv env) {
		final Player player = env.getPlayer();
		if (player.getRace() != Race.ASMODIANS) {
			return false;
		}
		// Classic 5.0: Ascend (2010) is auto-completed and never triggers a Lv 5 class selection popup.
		if (ClassChangeService.ensureClassic50AscensionCompleted(player, true)) {
			return closeDialogWindow(env);
		}
		return false;
	}

	@Override
	public boolean onEnterWorldEvent(QuestEnv env) {
		Player player = env.getPlayer();
		if (player.getRace() == Race.ASMODIANS) {
			return ClassChangeService.ensureClassic50AscensionCompleted(player, true);
		}
		return false;
	}

	@Override
	public void onLevelChangedEvent(Player player) {
		if (player.getRace() == Race.ASMODIANS) {
			ClassChangeService.ensureClassic50AscensionCompleted(player, true);
		}
	}
}
