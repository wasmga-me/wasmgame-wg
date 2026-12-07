if(_parent.v.nbrLife == 0)
{
   _root.v.interval = setInterval(function()
   {
      var _loc1_ = _parent;
      _loc1_.v.endSandwich = false;
      _loc1_.v.sandwichHeight = 1;
      _loc1_.v.fallNumber = 100;
      _loc1_.v.RandomBread = random(4) + 9;
      _loc1_.gotoAndStop("gameover");
      trace("retour pause");
      clearInterval(_root.v.interval);
   }
   ,250);
}
action = "";
gotoAndStop("Stop");
play();
