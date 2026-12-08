on(press){
   if(_parent.v.PauseWasPressed or _parent.v.HelpWasPressed or _parent.barre.action == "Swallow")
   {
      return undefined;
   }
   if(!_parent.v.QuitWasPressed)
   {
      _parent.v.pause = true;
      _parent.v.moving = false;
      _parent.barre.action = "pauseAction";
      _parent.barre.gotoAndPlay("pauseAction");
      _parent.mcQuit.play();
      _parent.v.QuitWasPressed = true;
   }
   else
   {
      _parent.v.QuitWasPressed = false;
      _parent.mcQuit.gotoAndStop(1);
      _parent.v.pause = false;
      _parent.barre.action = "retourPause";
      _parent.barre.gotoAndPlay("retourPause");
      _parent.controler.hideFallObj(true);
   }
}
