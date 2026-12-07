if(!_root.control.rshata())
{
   if(_root.control.rsir() && _root.control.rrkv2())
   {
      stop();
   }
   else if(!_root.control.rsir() && _root.control.rlkv2())
   {
      stop();
   }
}
else if(_root.control.rshata())
{
   if(_root.control.rsir() && _root.control.rlkv2())
   {
      stop();
   }
   else if(!_root.control.rsir() && _root.control.rrkv2())
   {
      stop();
   }
}
