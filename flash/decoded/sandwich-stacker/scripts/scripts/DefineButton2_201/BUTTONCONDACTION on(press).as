on(press){
   if(_parent.v.QuitWasPressed or _parent.v.HelpWasPressed or _parent.barre.action == "Swallow")
   {
      return undefined;
   }
   if(_parent.v.PauseWasPressed == undefined)
   {
      _parent.v.PauseWasPressed = false;
   }
   if(_parent.v.pause == false)
   {
      _parent.v.pause = true;
      _parent.v.moving = false;
      _parent.barre.action = "pauseAction";
      _parent.barre.gotoAndPlay("pauseAction");
      _parent.v.PauseWasPressed = true;
      _parent.gotoAndStop("pause");
      gotoAndStop(2);
   }
}
