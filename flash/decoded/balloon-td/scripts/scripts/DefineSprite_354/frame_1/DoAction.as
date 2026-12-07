var §\x01§ = 123;
var §\x0f§ = 1;
bloonpop1.inner.onRollOver = function()
{
   this._parent.gotoAndPlay(2);
};
bloonpop1.inner.onRollOut = function()
{
   this._parent.bloon.gotoAndPlay(1);
   this._parent.gotoAndStop(1);
};
bloonpop1.inner.onRelease = function()
{
   _visible = false;
   _parent.startrnd_btn._visible = true;
   _parent.td.Output("Welcome to Bloons Tower Defense! Stop the bloons escaping by building towers next to the maze. As you get more money build more towers or upgrade existing ones.");
};
bloonpop2.inner.onRollOver = function()
{
   this._parent.gotoAndPlay(2);
};
bloonpop2.inner.onRollOut = function()
{
   this._parent.bloon.gotoAndPlay(1);
   this._parent.gotoAndStop(1);
};
bloonpop2.inner.onRelease = function()
{
   getURL("http://www.ninjakiwi.com", "_blank");
};
bloonpop3.inner.onRollOver = function()
{
   this._parent.gotoAndPlay(2);
};
bloonpop3.inner.onRollOut = function()
{
   this._parent.bloon.gotoAndPlay(1);
   this._parent.gotoAndStop(1);
};
bloonpop3.inner.onRelease = function()
{
   getURL("http://www.bloonsworld.com", "_blank");
};
