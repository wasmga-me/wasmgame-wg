function menuInit()
{
   newgame_btn.onRelease = function()
   {
      startSound.stop("seashore.wav");
      _parent.gotoAndPlay("Freestyle");
   };
   viewscores_btn.onRelease = function()
   {
      scoreBoard_mc._visible = !scoreBoard_mc._visible;
      _root.menu_mc.menuDisable();
      clearInterval(scoreID);
      if(scoreBoard_mc._visible)
      {
         scoreID = setInterval(sb,"update",500);
      }
   };
   scoreBoard_mc.close_btn.sb = sb;
   scoreBoard_mc.close_btn.onRelease = function()
   {
      this.sb.stopLoading();
      scoreBoard_mc._visible = !scoreBoard_mc._visible;
      clearInterval(scoreID);
      _root.menu_mc.menuInit();
   };
   helpFile_mc.close_btn.onRelease = function()
   {
      trace("close me");
      helpFile_mc._visible = !helpFile_mc._visible;
      _root.menu_mc.menuInit();
   };
   howtoplay_btn.onRelease = function()
   {
      _root.menu_mc.menuDisable();
      helpFile_mc._visible = !helpFile_mc_visible;
   };
   site_link_btn.onRelease = function()
   {
      getURL("http://www.rawkins.com");
   };
}
function menuDisable()
{
   newgame_btn.onRelease = viewscores_btn.onRelease = howtoplay_btn = null;
}
var startSound = new Sound(this);
startSound.attachSound("seashore.wav");
startSound.start(0,100);
scoreBoard_mc._visible = false;
helpFile_mc._visible = false;
var scoreID;
menuInit();
var sb = new util.Scoreboard(scoreBoard_mc,"http://www.rawkins.com/games/do/");
trace(sb);
