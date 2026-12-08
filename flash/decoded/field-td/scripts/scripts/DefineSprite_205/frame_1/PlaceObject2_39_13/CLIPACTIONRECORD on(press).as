on(press){
   if(_root.startPanel.fade > 0)
   {
      return undefined;
   }
   _parent._visible = false;
   _parent._parent.challengeSelect._visible = true;
   _root.game.PlayButtonSound();
}
