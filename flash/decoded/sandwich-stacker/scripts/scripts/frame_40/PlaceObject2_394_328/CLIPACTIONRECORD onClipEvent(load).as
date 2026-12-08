onClipEvent(load){
   function Fall()
   {
   }
   function FiniSandwiche()
   {
      var _loc1_ = _parent;
      _loc1_.v.sandwichCumul++;
      _loc1_.v.nbrSandwich++;
      _loc1_["food" + (_loc1_.v.sandwichHeight - 1)].play();
      _loc1_.v.endSandwich = false;
      _loc1_.v.fallNumber = 100;
      var _loc2_ = 9;
      _loc1_.v.RandomBread = random(4) + _loc2_;
      _loc1_.barre.gotoAndPlay("Swallow");
      _loc1_.barre.action = "Swallow";
      if(_loc1_.v.score >= _loc1_.v.bonusLife)
      {
         if(_loc1_.v.lifeScale > _loc1_.v.nbrLife)
         {
            _loc1_.v.nbrLife++;
            _loc1_.Life = _loc1_.v.nbrLife;
         }
         _loc1_.v.bonusLife += 1000;
      }
   }
   function fallingObjectPause(theCallingObj)
   {
      if(_parent.v.pause)
      {
         theCallingObj.stop();
      }
      else
      {
         theCallingObj.play();
      }
   }
   function hideFallObj(state)
   {
      var _loc2_ = _parent;
      var _loc3_ = state;
      var _loc1_ = _loc2_.v.fallNumber;
      while(_loc2_["mc" add _loc1_] != null)
      {
         _loc2_["mc" add _loc1_]._visible = _loc3_;
         _loc1_ = _loc1_ - 1;
      }
   }
   _parent.v.referenceFrame = _parent._currentframe;
   _parent.v.endSandwich = false;
   _parent.v.sandwichHeight = 1;
   _parent.v.fallNumber = 100;
   var startRanBread = 9;
   _parent.v.RandomBread = random(4) + startRanBread;
   _parent.Life = _parent.v.nbrLife;
   _parent.score = _parent.v.score;
   intervFallObj = getTimer() + _parent.v.intervalFall;
   pauseWasPressed = false;
   _parent.v.pause = false;
}
