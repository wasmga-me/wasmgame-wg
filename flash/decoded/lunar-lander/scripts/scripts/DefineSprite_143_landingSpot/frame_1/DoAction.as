function setVisibility()
{
   trace("setVisibility called");
   if(this.landedOn)
   {
      this._visible = true;
   }
   else
   {
      this._visible = false;
   }
}
function testMe()
{
   trace("testMe called in clip " + this._name);
}
var spotNbr;
var landedOn;
var landingScore;
