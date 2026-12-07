txtCode.text = generateCode();
if(stagesPassed == 0)
{
   cheatMC._visible = 0;
}
armorbar.gotoAndStop(101 - int(armor / armortotal * 100));
if(temple == 1)
{
   temple_._visible = 0;
   temple__._visible = 1;
}
else
{
   temple__._visible = 0;
}
if(archeryrange == 1)
{
   archery_._visible = 0;
   archery__._visible = 1;
}
else
{
   archery__._visible = 0;
}
if(demolitionlab == 1)
{
   demolitionlab_._visible = 0;
   demolitionlab__._visible = 1;
}
else
{
   demolitionlab__._visible = 0;
}
if(workshop == 1)
{
   workshop_._visible = 0;
   workshop__._visible = 1;
}
else
{
   workshop__._visible = 0;
}
if(manapool == 1)
{
   manapool_._visible = 0;
   manapool__._visible = 1;
}
else
{
   manapool__._visible = 0;
}
