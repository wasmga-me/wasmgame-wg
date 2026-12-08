var i = 0;
while(i < 3)
{
   if(eval("_parent.bubble" + i)._y < -10)
   {
      eval("_parent.bubble" + i)._y = _parent.fishy._y - 2 * i;
      eval("_parent.bubble" + i)._x = _parent.fishy._x + _parent.fishy._xscale;
      eval("_parent.bubble" + i)._xscale = _parent.fishy._xscale;
      eval("_parent.bubble" + i)._yscale = _parent.fishy._yscale;
   }
   eval("_parent.bubble" + i)._y -= 2 + i / 4;
   i++;
}
_parent.ymove *= 0.97;
_parent.xmove *= 0.97;
_parent.f_swimming = 0;
if(key.isDown(16) && _parent.item_turbo == 1)
{
   _parent.swimspeed = 0.5;
}
else
{
   _parent.swimspeed = 0.25;
}
if(key.isDown(37))
{
   _parent.fishy._xscale = - _parent.f_size;
   _parent.xmove -= _parent.swimspeed;
   _parent.f_swimming = 1;
}
else if(key.isDown(39))
{
   _parent.fishy._xscale = _parent.f_size;
   _parent.xmove += _parent.swimspeed;
   _parent.f_swimming = 1;
}
if(key.isDown(38))
{
   _parent.ymove -= _parent.swimspeed;
   _parent.f_swimming = 1;
}
else if(key.isDown(40))
{
   _parent.ymove += _parent.swimspeed;
   _parent.f_swimming = 1;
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
   if(eval("_parent.fish" + this.i)._x > 650 || eval("_parent.fish" + this.i)._x < -100)
   {
      _parent.fishsize[i] = random(72) + 2;
      _parent.fishspeed[i] = (random(6) - 3) * 2;
      if(_parent.fishspeed[i] == 0)
      {
         _parent.fishspeed[i] = 2;
      }
      eval("_parent.fish" + this.i)._yscale = _parent.fishsize[i];
      if(_parent.fishspeed[i] > 0)
      {
         eval("_parent.fish" + this.i)._x = -90;
         eval("_parent.fish" + this.i)._xscale = _parent.fishsize[i];
      }
      else
      {
         eval("_parent.fish" + this.i)._x = 640;
         eval("_parent.fish" + this.i)._xscale = - _parent.fishsize[i];
      }
      eval("_parent.fish" + this.i)._y = random(400);
      aColor = new Color(eval("_parent.fish" + this.i));
      aColorTransform = new Object();
      aColorTransform.ba = _parent.fishsize[i] * 3.5;
      aColorTransform.ra = 255 - _parent.fishsize[i] * 3.5;
      aColorTransform.ga = 100;
      aColor.setTransform(aColorTransform);
   }
   i++;
}
