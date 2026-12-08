function goFrame()
{
   user_high = "Your High Score: " + _root.addCommas(_root.hiscore) + " ft";
   if(dist >= _root.hiscore)
   {
      _root.hiscore = dist;
      user_high = "Your High Score: " + _root.addCommas(_root.hiscore) + " ft";
      _root.catHealth = dist;
      stop();
   }
   else
   {
      gotoAndStop(2);
   }
}
stop();
_Y = 350;
if(!_root.hiscore)
{
   _root.hiscore = 0;
   _root.catHealth = 0;
}
_visible = false;
this.onEnterFrame = function()
{
   _X = 325;
   if(go)
   {
      _visible = true;
      if(_Y > 100)
      {
         _Y = _Y - 25;
      }
      else
      {
         go = false;
      }
   }
   if(Key.isDown(32) && _root.kitty.dead && _root.active)
   {
      _root.play();
   }
};
