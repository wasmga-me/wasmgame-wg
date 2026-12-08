package
{
   public dynamic class YesNoPopup extends msg_popup_yn
   {
      
      internal var main:Object;
      
      public function YesNoPopup(param1:Object, param2:String, param3:String)
      {
         super();
         main = param1;
         init(param2,param3);
      }
      
      public function init(param1:String, param2:String) : void
      {
         msgt.text = param1;
         msgbox.text = param2;
      }
   }
}

