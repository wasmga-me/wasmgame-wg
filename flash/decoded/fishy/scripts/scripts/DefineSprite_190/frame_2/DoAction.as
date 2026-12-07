var i = 0;
while(i < 3)
{
   eval("_parent.bubble" + i)._y -= 2 + i / 4;
   i++;
}
_parent.ymove *= 0.97;
_parent.xmove *= 0.97;
if(key.isDown(37))
{
   _parent.fishy._xscale = - _parent.f_size;
   _parent.xmove -= _parent.swimspeed;
}
else if(key.isDown(39))
{
   _parent.fishy._xscale = _parent.f_size;
   _parent.xmove += _parent.swimspeed;
}
if(key.isDown(38))
{
   _parent.ymove -= _parent.swimspeed;
}
else if(key.isDown(40))
{
   _parent.ymove += _parent.swimspeed;
}
_parent.fishy._x += _parent.xmove;
if(_parent.fishy._x > 550)
{
   _parent.fishy._x = 0;
}
if(_parent.fishy._x < 0)
{
   _parent.fishy._x = 550;
}
if(_parent.fishy._y + _parent.ymove < 395 && _parent.fishy._y + _parent.ymove > 5)
{
   _parent.fishy._y += _parent.ymove;
}
else
{
   _parent.ymove = 0;
}
var i = 1;
while(i <= 10)
{
   eval("_parent.fish" + this.i)._x += _parent.fishspeed[i];
   if(Math.abs(eval("_parent.fish" + i)._x - _parent.fishy._x) < _parent.f_size + _parent.fishsize[i])
   {
      if(Math.abs(eval("_parent.fish" + i)._y - _parent.fishy._y) < (_parent.f_size + _parent.fishsize[i]) / 3)
      {
         if(_parent.f_size > _parent.fishsize[i])
         {
            if(_parent.sound == 1)
            {
               _parent.SFXburp.start(0,1);
            }
            _parent.fishy.gotoAndPlay(7);
            eval("_parent.fish" + i)._x = 700;
            _parent.f_size += _parent.fishsize[i] / 50;
            _parent.fishy._xscale = _parent.f_size;
            _parent.fishy._yscale = _parent.f_size;
            _parent.score += _parent.fishsize[i] * 6;
            var b = 0;
            while(b < 5)
            {
               eval("_parent.bfishbone" + b)._visible = 0;
               eval("_parent.fishbone" + b)._visible = 0;
               b++;
            }
            _parent.deadfish += 1;
            var bones = _parent.deadfish;
            var b = 1;
            while(bones >= 25)
            {
               bones -= 25;
               eval("_parent.pfishbone" + b)._visible = 1;
               b += 1;
            }
            var b = 1;
            while(bones >= 5)
            {
               bones -= 5;
               eval("_parent.bfishbone" + b)._visible = 1;
               b += 1;
            }
            var b = 1;
            while(bones >= 1)
            {
               bones -= 1;
               eval("_parent.fishbone" + b)._visible = 1;
               b += 1;
            }
            if(_parent.f_size > 300)
            {
               _parent.gotoAndStop(19);
            }
         }
         else
         {
            _parent.gotoAndStop(16);
         }
      }
   }
   i++;
}
