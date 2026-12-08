stop();
beam._visible = 0;
paused._visible = 0;
if(sound == 0)
{
   stopAllSounds();
   SFXbirds.stop();
   SFXbirds2.stop();
}
addConverts(0);
castle.gotoAndStop(Math.min(int(armortotal / 100),90));
castle2.gotoAndStop(Math.min(int(armortotal / 100),90));
var i = 1;
while(i < 5)
{
   eval("cloud" + i)._x = random(620);
   eval("cloud" + i)._y = random(100);
   cloudvel[i] = random(10) / 20 + 1;
   if(i > 2)
   {
      cloudvel[i] /= 2;
   }
   eval("cloud" + i)._x -= cloudvel[i];
   i++;
}
if(archeryrange == 0)
{
   castle.archerflag._visible = 0;
}
if(workshop == 0)
{
   castle.craftsmenflag._visible = 0;
}
if(manapool == 0)
{
   castle.wizardflag._visible = 0;
}
var i = 1;
while(i < 9)
{
   if(archers < i)
   {
      eval("castle.archer" + i)._visible = 0;
   }
   i++;
}
manatotal = wizards * 100 + 400;
if(wizards == 0)
{
   manabar._visible = 0;
}
manabar._xscale = Math.min(manatotal,2100) / 100 * 2;
manabar._x = 250 + Math.min(manatotal,2100) / 100 * 2;
var i = 0;
while(i < stickmin)
{
   with(eval("stickA" + i))
   {
      _visible = 0;
   }
   i++;
}
var i = stickmax;
while(i < maxSticks)
{
   with(eval("stickA" + i))
   {
      _visible = 0;
   }
   i++;
}
