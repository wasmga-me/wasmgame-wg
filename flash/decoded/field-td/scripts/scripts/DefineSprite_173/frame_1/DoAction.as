function Show()
{
   fade = 0;
   this.cacheAsBitmap = true;
   this._visible = true;
   this._alpha = fade;
   this.onEnterFrame = function()
   {
      fade += 20;
      this._alpha = fade;
      if(fade >= 80)
      {
         this.cacheAsBitmap = false;
         this._alpha = 80;
         clearInterval(intervalID);
         intervalId = setInterval(this,"executeCallback",1000);
         this.onEnterFrame = "";
      }
   };
}
function Hide()
{
   fade = 80;
   this.cacheAsBitmap = true;
   this.onEnterFrame = function()
   {
      fade -= 10;
      this._alpha = fade;
      if(fade <= 0)
      {
         this.cacheAsBitmap = false;
         this._visible = false;
         this._alpha = 0;
         this.onEnterFrame = "";
      }
   };
}
function executeCallback()
{
   clearInterval(intervalId);
   Hide();
}
var intervalId = 0;
var fade;
