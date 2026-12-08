pby = _Y - _parent.ball._y + (random(16) - 8);
if(_root.snd)
{
   _parent.schlag.setVolume(50);
   _parent.schlag.start();
}
if(pby < 80 and pby > 10)
{
   if(_root.snd)
   {
      _parent.hui.setVolume(50);
      _parent.hui.start();
   }
   _parent.ball.xspeed = (145 - pby) / -3;
   _parent.ball.yspeed = -45 - _parent.ball.xspeed;
   _parent.ball.act = "fly";
   _parent.ball.gotoAndPlay("fly");
   _parent.schlagx = _X;
}
