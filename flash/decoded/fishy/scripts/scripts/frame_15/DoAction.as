stop();
if(sound == 1)
{
   SFXsplash.start(0,1);
}
var p = 1;
while(p < 11)
{
   eval("plant" + p).gotoAndPlay(random(160));
   p++;
}
var b = 0;
while(b < 5)
{
   eval("pfishbone" + b)._visible = 0;
   eval("bfishbone" + b)._visible = 0;
   eval("fishbone" + b)._visible = 0;
   b++;
}
var b = 5;
while(b < 18)
{
   eval("pfishbone" + b)._visible = 0;
   b++;
}
var deadfish = 0;
var score = 0;
var xmove = 0;
var ymove = 7;
var swimspeed = 1;
var f_swimming = 0;
var f_size = 15;
fishy._xscale = f_size;
fishy._yscale = f_size;
fishsize = new Array();
fishspeed = new Array();
var i = 1;
while(i <= 10)
{
   fishsize[i] = random(72) + 2;
   eval("fish" + this.i)._xscale = fishsize[i];
   eval("fish" + this.i)._yscale = fishsize[i];
   fishspeed[i] = (random(6) - 3) * 2;
   if(fishspeed[i] == 0)
   {
      fishspeed[i] = 2;
   }
   if(fishspeed[i] > 0)
   {
      eval("fish" + this.i)._x = -90;
      eval("fish" + this.i)._xscale = _parent.fishsize[i];
   }
   else
   {
      eval("fish" + this.i)._x = 640;
      eval("fish" + this.i)._xscale = - fishsize[i];
   }
   eval("fish" + this.i)._y = random(400);
   aColor = new Color(eval("fish" + this.i));
   aColorTransform = new Object();
   aColorTransform.ba = fishsize[i] * 3.5;
   aColorTransform.ra = 255 - fishsize[i] * 3.5;
   aColorTransform.ga = 100;
   aColor.setTransform(aColorTransform);
   i++;
}
