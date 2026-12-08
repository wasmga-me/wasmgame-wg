_parent.landmask["maskstone" + _name.slice(5)].gotoAndStop(2);
passable = false;
if(_global.selectedness == "block")
{
   if(_parent.block._currentframe == 1)
   {
      type = "up";
   }
   if(_parent.block._currentframe == 41)
   {
      type = "far";
   }
   if(_parent.block._currentframe == 81)
   {
      type = "long";
   }
   _parent.block.overair2(type,false);
}
else
{
   _parent.block2.overair2("up",false);
   _parent.block3.overair2("up",false);
}
