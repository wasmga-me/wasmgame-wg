turn = 1;
_root.birdmode = true;
stop();
_xscale = 50;
_yscale = 50;
_root.sign._xscale = 200;
_root.sign._yscale = 200;
_X = 100;
_Y = 100;
kankaku = 60;
this.onEnterFrame = function()
{
   var _loc1_ = _root;
   if(time++ % kankaku == 0)
   {
      _loc1_.attachMovie("tori","tori" + ++torid,torid);
      _loc1_["tori" + torid]._x = Math.round(Math.random()) * 840 - 220;
      _loc1_["tori" + torid]._y = Math.random() * 100 - 100;
   }
};
