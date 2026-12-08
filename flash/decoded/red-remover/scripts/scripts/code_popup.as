package
{
   import flash.display.MovieClip;
   import flash.display.SimpleButton;
   import flash.text.TextField;
   
   [Embed(source="/_assets/assets.swf", symbol="symbol293")]
   public dynamic class code_popup extends MovieClip
   {
      
      public var okbtn:SimpleButton;
      
      public var urlBox:TextField;
      
      public var bg_cover:MovieClip;
      
      public var submitbtn:SimpleButton;
      
      public var titleBox:TextField;
      
      public var authorBox:TextField;
      
      public var cancelbtn:SimpleButton;
      
      public var forumbtn:SimpleButton;
      
      public var urlt:String;
      
      public function code_popup()
      {
         super();
         addFrameScript(0,frame1,1,frame2,2,frame3);
      }
      
      internal function frame3() : *
      {
         urlBox.text = urlt;
      }
      
      internal function frame1() : *
      {
         urlt = "";
         stop();
      }
      
      internal function frame2() : *
      {
         stop();
      }
   }
}

