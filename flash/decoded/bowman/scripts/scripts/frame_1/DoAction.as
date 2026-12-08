lineStyle(1,6710886);
moveTo(-5000,265);
lineTo(0,265);
lineTo(5000,265);
stop();
if(index == undefined)
{
   index = true;
}
if(wall == undefined)
{
   wall = false;
}
if(wind == undefined)
{
   wind = 0;
}
if(_root.wind != 0)
{
   _root.wind = Math.random() - 0.5;
}
if(_root.syokiHP == undefined)
{
   _root.syokiHP = 2;
}
hitoHP = _root.syokiHP;
hito2HP = _root.syokiHP;
_root.birdmode = false;
this.onEnterFrame = function()
{
};
