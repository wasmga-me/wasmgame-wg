onClipEvent(load){
   function goToPlay()
   {
      var _loc1_ = _parent;
      _loc1_.v.HelpWasPressed = false;
      _loc1_.v.pause = false;
      _loc1_.barre.action = "retourPause";
      _loc1_.barre.gotoAndPlay("retourPause");
      if(_loc1_.v.nbrLife <= 0)
      {
         _root.v.intervalInstructions = setInterval(function()
         {
            var _loc1_ = _parent;
            _loc1_.v.endSandwich = false;
            _loc1_.v.sandwichHeight = 1;
            _loc1_.v.fallNumber = 100;
            _loc1_.v.RandomBread = random(4) + 9;
            _loc1_.gotoAndStop("gameover");
            clearInterval(_root.v.intervalInstructions);
         }
         ,250);
      }
      this.gotoAndStop(1);
      _loc1_.controler.hideFallObj(true);
   }
   function goToBack()
   {
      var _loc1_ = _parent;
      var _loc2_ = _root;
      _loc1_.v.HelpWasPressed = false;
      _loc1_.v.pause = false;
      _loc1_.barre.action = "retourPause";
      _loc1_.barre.gotoAndPlay("retourPause");
      if(_loc1_.v.nbrLife <= 0)
      {
         _loc2_.v.intervalInstructions = setInterval(function()
         {
            var _loc1_ = _parent;
            _loc1_.v.endSandwich = false;
            _loc1_.v.sandwichHeight = 1;
            _loc1_.v.fallNumber = 100;
            _loc1_.v.RandomBread = random(4) + 9;
            trace("gotoPlay" + _root.v.interval);
            _loc1_.gotoAndStop("gameover");
            clearInterval(_root.v.intervalInstructions);
         }
         ,250);
      }
      this.gotoAndStop(1);
      _loc1_.controler.hideFallObj(true);
   }
}
