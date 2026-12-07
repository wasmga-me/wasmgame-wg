package rr_fla
{
   import flash.display.MovieClip;
   
   [Embed(source="/_assets/assets.swf", symbol="symbol26")]
   public dynamic class bgeyes_5 extends MovieClip
   {
      
      public function bgeyes_5()
      {
         super();
         addFrameScript(0,frame1,712,frame713);
      }
      
      internal function frame713() : *
      {
         gotoAndPlay(2);
      }
      
      internal function frame1() : *
      {
         gotoAndPlay(Math.ceil(Math.random() * 500) + 1);
      }
   }
}

