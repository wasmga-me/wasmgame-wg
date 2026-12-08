on(press){
   if(!_parent.v.QuitWasPressed and !_parent.v.PauseWasPressed and _parent.barre.action != "Swallow")
   {
      _parent.v.pause = true;
      _parent.v.moving = false;
      _parent.barre.action = "pauseAction";
      _parent.barre.gotoAndPlay("pauseAction");
      _parent.instructions.gotoAndStop(2);
      _parent.v.HelpWasPressed = true;
      _parent.controler.hideFallObj(false);
   }
}
