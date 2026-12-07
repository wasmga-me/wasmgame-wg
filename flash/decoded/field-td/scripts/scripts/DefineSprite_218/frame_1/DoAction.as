function Show()
{
   _visible = true;
   challengeSelect._visible = false;
   funSelect._visible = false;
   levelSelect._visible = true;
}
function Fade()
{
   fade = 100;
   this.cacheAsBitmap = true;
   this.onEnterFrame = function()
   {
      fade -= 10;
      this._alpha = fade;
      this.filters = [new flash.filters.BlurFilter((100 - fade) / 5,0,3)];
      if(fade <= 0)
      {
         this.filters = [new flash.filters.GlowFilter(16750848,0.8,10,10,2,3)];
         this.cacheAsBitmap = false;
         this._visible = false;
         this._alpha = 100;
         this.onEnterFrame = "";
      }
   };
}
var fade;
this.filters = [new flash.filters.GlowFilter(16750848,0.8,10,10,2,3)];
challengeSelect._visible = false;
funSelect._visible = false;
