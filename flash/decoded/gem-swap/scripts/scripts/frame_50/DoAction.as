stop();
if(!haveLocalizedFrame50)
{
   if(!ShowMute)
   {
      mute._visible = false;
   }
   if(!ShowHelp)
   {
      help._visible = false;
   }
   if(!ShowUpsell)
   {
      UpgradeButton._visible = false;
   }
   _root.Localizer.Localize("_root.Text_Score","Score");
   _root.Localizer.LocalizeButton("_root.NewGameButton","NewGame");
   _root.Localizer.LocalizeButton("_root.UpgradeButton","Upgrade");
   _root.Localizer.LocalizeButton("_root.SimpleButton","Mode1");
   _root.Localizer.LocalizeButton("_root.TimedButton","Mode2");
   _root.Localizer.LocalizeDropShadow("_root.newgame.Text_Title","NewGameTitle");
   _root.Localizer.LocalizeButton("_root.newgame.YesButton","NewGameYes");
   _root.Localizer.LocalizeButton("_root.newgame.NoButton","NewGameNo");
   _root.Localizer.LocalizeDropShadow("_root.suspend.Text_Title","PauseTitle");
   _root.Localizer.LocalizeButton("_root.suspend.PlayButton","PausePlay");
   _root.Localizer.LocalizeDropShadow("_root.illegal.Text_Title","IllegalTitle");
   _root.Localizer.LocalizeButton("_root.illegal.HelpButton","IllegalHelp");
   _root.Localizer.LocalizeButton("_root.illegal.PlayButton","IllegalPlay");
   _root.Localizer.Localize("_root.illegal.Text_Explanation","IllegalExplanation");
   _root.assist.ShowOptions = true;
   _root.Localizer.LocalizeButton("_root.assist.PlayButton","AssistPlay");
   _root.Localizer.LocalizeButton("_root.assist.PlaySimpleButton","AssistPlaySimple");
   _root.Localizer.LocalizeButton("_root.assist.PlayTimedButton","AssistPlayTimed");
   _root.Localizer.Localize("_root.assist.Text_HelpTip1","AssistTip1");
   _root.Localizer.Localize("_root.assist.Text_HelpTip2","AssistTip2");
   _root.Localizer.Localize("_root.assist.Text_HelpTip3","AssistTip3");
   _root.Localizer.Localize("_root.assist.Text_HelpTip4","AssistTip4");
   _root.Localizer.Localize("_root.assist.Text_HelpTip5","AssistTip5");
   _root.Localizer.LocalizeDropShadow("_root.endgame.Text_Title","EndGameTitle");
   _root.Localizer.LocalizeButton("_root.endgame.PlayButton","EndGamePlay");
   _root.Localizer.Localize("_root.endgame.Text_Duration","EndGameDuration");
   _root.Localizer.Localize("_root.endgame.Text_Cleared","EndGameCleared");
   _root.Localizer.Localize("_root.endgame.Text_PerMinute","EndGamePerMinute");
   _root.Localizer.Localize("_root.endgame.Text_BestMove","EndGameBestMove");
   if(_root.Localizer.BarBonus != null)
   {
      _root.Localizer.Localize("_root.Text_BarBonus","BarBonus");
      _root.flash._visible = false;
   }
   else
   {
      _root.Text_BarBonus._visible = false;
   }
   haveLocalizedFrame50 = true;
   okay = false;
   doPause(assist);
}
