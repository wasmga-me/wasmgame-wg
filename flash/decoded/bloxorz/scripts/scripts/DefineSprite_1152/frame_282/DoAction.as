stop();
_global.selectedness = "block2";
_parent.block2.gotoAndPlay("spawn");
_parent.block3.gotoAndPlay("spawn2");
_parent.block2.selecta.gotoAndPlay(2);
_parent.block2.xp = _parent.levels[level][12]["swatch" + xp + "" + yp][0];
_parent.block2.yp = _parent.levels[level][12]["swatch" + xp + "" + yp][1];
_parent.block3.xp = _parent.levels[level][12]["swatch" + xp + "" + yp][2];
_parent.block3.yp = _parent.levels[level][12]["swatch" + xp + "" + yp][3];
if(_parent.block2.getDepth() > _parent.block3.getDepth())
{
   _parent.block2.swapDepths(_parent.block3.getDepth());
}
