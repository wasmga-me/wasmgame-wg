function gotoUrl(url)
{
   getURL(url,"_blank");
}
_root.brickNum1 = 30;
_root.obstakelNum1 = 0;
_root.starter._visible = true;
myLevels = _currentframe - 1;
_root.numLives = 3;
_root.myScore = 0;
_root.combibonus = 0;
_root.bonushighlite._visible = false;
_root.hithighlite._visible = false;
movieclip.prototype.wabber = function(multiplikator, xskal, yskal, ratio)
{
   sX = Number(sX * multiplikator) + Number((xskal - _xscale) * ratio);
   sY = Number(sY * multiplikator) + Number((yskal - _yscale) * ratio);
   _xscale = _xscale + sX;
   _yscale = _yscale + sY;
};
stop();
