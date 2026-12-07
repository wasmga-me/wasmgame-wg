function setvisstart()
{
   _root.lmis1._visible = lmv1;
   _root.lmis2._visible = lmv2;
   _root.lmis3._visible = lmv3;
   _root.lkan1._visible = lkv1;
   _root.lkan1.gotoAndStop(1);
   _root.lkan1.rlash1.gotoAndStop(1);
   _root.lkan1.rbody1.gotoAndStop(1);
   _root.lkan2._visible = lkv2;
   _root.lkan2.gotoAndStop(1);
   _root.lkan2.rlash2.gotoAndStop(1);
   _root.lkan2.rbody2.gotoAndStop(1);
   _root.lkan3._visible = lkv3;
   _root.lkan3.gotoAndStop(1);
   _root.lkan3.rlash3.gotoAndStop(1);
   _root.lkan3.rbody3.gotoAndStop(1);
}
function setvis()
{
   if(!smrv)
   {
      _root.siras.zafa.msitr.gotoAndPlay(1);
   }
   if(!smlv)
   {
      _root.siras.zafa.msitl.gotoAndPlay(1);
   }
   if(!skrv)
   {
      _root.siras.zafa.ksitr.gotoAndPlay(1);
   }
   if(!sklv)
   {
      _root.siras.zafa.ksitl.gotoAndPlay(1);
   }
   _root.siras.zafa.msitr._visible = smrv;
   _root.siras.zafa.msitl._visible = smlv;
   _root.siras.zafa.ksitr._visible = skrv;
   _root.siras.zafa.ksitl._visible = sklv;
   if(lmv1 && lmv2 && lmv3 && lkv1 && lkv2 && lkv3)
   {
      _root.lkan1.rlash1.gotoAndStop(1);
      _root.lkan1.rbody1.gotoAndStop(1);
      _root.lkan2.rlash2.gotoAndStop(1);
      _root.lkan2.rbody2.gotoAndStop(1);
      _root.lkan3.rlash3.gotoAndStop(1);
      _root.lkan3.rbody3.gotoAndStop(1);
      free = false;
      _root.gotoAndPlay("goal");
   }
}
function stopunvis()
{
   if(!rkv1)
   {
      stop();
   }
   if(!rkv2)
   {
      stop();
   }
   if(!rkv3)
   {
      stop();
   }
   if(!lkv1)
   {
      stop();
   }
   if(!lkv2)
   {
      stop();
   }
   if(!lkv3)
   {
      stop();
   }
}
function swapsrl()
{
   if(smrv && sklv)
   {
      smrv = false;
      smlv = true;
      sklv = false;
      skrv = true;
   }
   else if(smlv && skrv)
   {
      smlv = false;
      smrv = true;
      skrv = false;
      sklv = true;
   }
   else if(smlv && !sr)
   {
      smlv = false;
      smrv = true;
      sl = false;
      sr = true;
   }
   else if(sklv && !sr)
   {
      sklv = false;
      skrv = true;
      sl = false;
      sr = true;
   }
}
function setsl()
{
   sl = !sl;
}
function setsr()
{
   sr = !sr;
}
function rsr()
{
   return sr;
}
function rsl()
{
   return sl;
}
function setfree()
{
   free = !free;
}
function rfree()
{
   return free;
}
function rshata()
{
   return shata;
}
function rfail()
{
   return fail;
}
function rrkv1()
{
   return rkv1;
}
function rlkv1()
{
   return lkv1;
}
function rrkv2()
{
   return rkv2;
}
function rlkv2()
{
   return lkv2;
}
function rrkv3()
{
   return rkv3;
}
function rlkv3()
{
   return lkv3;
}
function rsklv()
{
   return sklv;
}
function rskrv()
{
   return skrv;
}
function setskrv()
{
   skrv = true;
}
function sethoter()
{
   if(smlv && smrv)
   {
      _root.siras.zafa.msitr._visible = true;
      _root.siras.zafa.msitl._visible = true;
      _root.siras.zafa.ksitr._visible = false;
      _root.siras.zafa.ksitl._visible = false;
      _root.siras.zafa.msitr.gotoAndPlay("move");
      _root.siras.zafa.msitl.gotoAndPlay("move");
   }
   else if(smlv && skrv)
   {
      _root.siras.zafa.msitr._visible = false;
      _root.siras.zafa.msitl._visible = true;
      _root.siras.zafa.ksitr._visible = true;
      _root.siras.zafa.ksitl._visible = false;
      _root.siras.zafa.ksitr.gotoAndPlay("move");
      _root.siras.zafa.msitl.gotoAndPlay("move");
   }
   else if(sklv && skrv)
   {
      _root.siras.zafa.msitr._visible = false;
      _root.siras.zafa.msitl._visible = false;
      _root.siras.zafa.ksitr._visible = true;
      _root.siras.zafa.ksitl._visible = true;
      _root.siras.zafa.ksitr.gotoAndPlay("move");
      _root.siras.zafa.ksitl.gotoAndPlay("move");
   }
   else if(sklv && smrv)
   {
      _root.siras.zafa.msitr._visible = true;
      _root.siras.zafa.msitl._visible = false;
      _root.siras.zafa.ksitr._visible = false;
      _root.siras.zafa.ksitl._visible = true;
      _root.siras.zafa.msitr.gotoAndPlay("move");
      _root.siras.zafa.ksitl.gotoAndPlay("move");
   }
   else if(smlv)
   {
      _root.siras.zafa.msitr._visible = false;
      _root.siras.zafa.msitl._visible = true;
      _root.siras.zafa.ksitr._visible = false;
      _root.siras.zafa.ksitl._visible = false;
      _root.siras.zafa.msitl.gotoAndPlay("move");
   }
   else if(sklv)
   {
      _root.siras.zafa.msitr._visible = false;
      _root.siras.zafa.msitl._visible = false;
      _root.siras.zafa.ksitr._visible = false;
      _root.siras.zafa.ksitl._visible = true;
      _root.siras.zafa.ksitl.gotoAndPlay("move");
   }
   else if(smrv)
   {
      _root.siras.zafa.msitr._visible = false;
      _root.siras.zafa.msitl._visible = true;
      _root.siras.zafa.ksitr._visible = false;
      _root.siras.zafa.ksitl._visible = false;
      sr = false;
      smrv = false;
      sl = true;
      smlv = true;
      _root.siras.zafa.msitl.gotoAndPlay("move");
   }
   else if(skrv)
   {
      _root.siras.zafa.msitr._visible = false;
      _root.siras.zafa.msitl._visible = false;
      _root.siras.zafa.ksitr._visible = false;
      _root.siras.zafa.ksitl._visible = true;
      sr = false;
      skrv = false;
      sl = true;
      sklv = true;
      _root.siras.zafa.ksitl.gotoAndPlay("move");
   }
}
function renable()
{
   if(shata)
   {
      _root.rkan1.bk1._visible = false;
      _root.rkan1.bk2._visible = false;
      _root.rkan2.bk3._visible = false;
      _root.rkan2.bk4._visible = false;
      _root.rkan3.bk5._visible = false;
      _root.rkan3.bk6._visible = false;
      _root.rmis1.bm1._visible = false;
      _root.rmis1.bm2._visible = false;
      _root.rmis2.bm3._visible = false;
      _root.rmis2.bm4._visible = false;
      _root.rmis3.bm5._visible = false;
      _root.rmis3.bm6._visible = false;
      _root.lkan1.bk1._visible = false;
      _root.lkan1.bk2._visible = false;
      _root.lkan2.bk3._visible = false;
      _root.lkan2.bk4._visible = false;
      _root.lkan3.bk5._visible = false;
      _root.lkan3.bk6._visible = false;
      _root.lmis1.bm1._visible = false;
      _root.lmis1.bm2._visible = false;
      _root.lmis2.bm3._visible = false;
      _root.lmis2.bm4._visible = false;
      _root.lmis3.bm5._visible = false;
      _root.lmis3.bm6._visible = false;
   }
   else if(sir)
   {
      _root.rkan1.bk1._visible = !(sr && sl);
      _root.rkan1.bk2._visible = !(sr && sl);
      _root.rkan2.bk3._visible = !(sr && sl);
      _root.rkan2.bk4._visible = !(sr && sl);
      _root.rkan3.bk5._visible = !(sr && sl);
      _root.rkan3.bk6._visible = !(sr && sl);
      _root.rmis1.bm1._visible = !(sr && sl);
      _root.rmis1.bm2._visible = !(sr && sl);
      _root.rmis2.bm3._visible = !(sr && sl);
      _root.rmis2.bm4._visible = !(sr && sl);
      _root.rmis3.bm5._visible = !(sr && sl);
      _root.rmis3.bm6._visible = !(sr && sl);
      _root.lkan1.bk1._visible = false;
      _root.lkan1.bk2._visible = false;
      _root.lkan2.bk3._visible = false;
      _root.lkan2.bk4._visible = false;
      _root.lkan3.bk5._visible = false;
      _root.lkan3.bk6._visible = false;
      _root.lmis1.bm1._visible = false;
      _root.lmis1.bm2._visible = false;
      _root.lmis2.bm3._visible = false;
      _root.lmis2.bm4._visible = false;
      _root.lmis3.bm5._visible = false;
      _root.lmis3.bm6._visible = false;
   }
   else if(!sir)
   {
      _root.lkan1.bk1._visible = !(sr && sl);
      _root.lkan1.bk2._visible = !(sr && sl);
      _root.lkan2.bk3._visible = !(sr && sl);
      _root.lkan2.bk4._visible = !(sr && sl);
      _root.lkan3.bk5._visible = !(sr && sl);
      _root.lkan3.bk6._visible = !(sr && sl);
      _root.lmis1.bm1._visible = !(sr && sl);
      _root.lmis1.bm2._visible = !(sr && sl);
      _root.lmis2.bm3._visible = !(sr && sl);
      _root.lmis2.bm4._visible = !(sr && sl);
      _root.lmis3.bm5._visible = !(sr && sl);
      _root.lmis3.bm6._visible = !(sr && sl);
      _root.rkan1.bk1._visible = false;
      _root.rkan1.bk2._visible = false;
      _root.rkan2.bk3._visible = false;
      _root.rkan2.bk4._visible = false;
      _root.rkan3.bk5._visible = false;
      _root.rkan3.bk6._visible = false;
      _root.rmis1.bm1._visible = false;
      _root.rmis1.bm2._visible = false;
      _root.rmis2.bm3._visible = false;
      _root.rmis2.bm4._visible = false;
      _root.rmis3.bm5._visible = false;
      _root.rmis3.bm6._visible = false;
   }
}
function rsir()
{
   return sir;
}
function mjumpcheck()
{
   if(free)
   {
      free = setfree();
      if(sl && !sr)
      {
         result = "jumpin-right";
         _root.control.setsr();
         return result;
      }
      if(!sl)
      {
         result = "jumpin-left";
         _root.control.setsl();
         return result;
      }
      return 1;
   }
   return 1;
}
function msetsiravis(rl)
{
   if(rl)
   {
      smrv = sr;
   }
   else if(!rl)
   {
      smlv = sl;
   }
}
function ksetsiravis(rl)
{
   if(rl)
   {
      skrv = sr;
   }
   else if(!rl)
   {
      sklv = sl;
   }
}
function mover1(rl, mk)
{
   if(mk && rl)
   {
      _root.rmis1.gotoAndPlay("jumpin-over");
   }
   else if(mk && !rl)
   {
      _root.lmis1.gotoAndPlay("jumpin-over");
   }
   else if(!mk && !rl)
   {
      _root.lkan1.gotoAndPlay("jumpin-over");
   }
   else if(!mk && rl)
   {
      _root.rkan1.gotoAndPlay("jumpin-over");
   }
}
function mover2(rl, mk)
{
   if(mk && rl)
   {
      _root.rmis2.gotoAndPlay("jumpin-over");
   }
   else if(mk && !rl)
   {
      _root.lmis2.gotoAndPlay("jumpin-over");
   }
   else if(!mk && !rl)
   {
      _root.lkan2.gotoAndPlay("jumpin-over");
   }
   else if(!mk && rl)
   {
      _root.rkan2.gotoAndPlay("jumpin-over");
   }
}
function mover3(rl, mk)
{
   if(mk && rl)
   {
      _root.rmis3.gotoAndPlay("jumpin-over");
   }
   else if(mk && !rl)
   {
      _root.lmis3.gotoAndPlay("jumpin-over");
   }
   else if(!mk && !rl)
   {
      _root.lkan3.gotoAndPlay("jumpin-over");
   }
   else if(!mk && rl)
   {
      _root.rkan3.gotoAndPlay("jumpin-over");
   }
}
function mout1(rl, mk)
{
   if(mk && rl)
   {
      _root.rmis1.gotoAndPlay(1);
   }
   else if(mk && !rl)
   {
      _root.lmis1.gotoAndPlay(1);
   }
   else if(!mk && !rl)
   {
      _root.lkan1.gotoAndPlay(1);
   }
   else if(!mk && rl)
   {
      _root.rkan1.gotoAndPlay(1);
   }
}
function mout2(rl, mk)
{
   if(mk && rl)
   {
      _root.rmis2.gotoAndPlay(1);
   }
   else if(mk && !rl)
   {
      _root.lmis2.gotoAndPlay(1);
   }
   else if(!mk && !rl)
   {
      _root.lkan2.gotoAndPlay(1);
   }
   else if(!mk && rl)
   {
      _root.rkan2.gotoAndPlay(1);
   }
}
function mout3(rl, mk)
{
   if(mk && rl)
   {
      _root.rmis3.gotoAndPlay(1);
   }
   else if(mk && !rl)
   {
      _root.lmis3.gotoAndPlay(1);
   }
   else if(!mk && !rl)
   {
      _root.lkan3.gotoAndPlay(1);
   }
   else if(!mk && rl)
   {
      _root.rkan3.gotoAndPlay(1);
   }
}
function mpress1(rl, mk)
{
   if(mk && rl)
   {
      _root.rmis1.gotoAndPlay(_root.control.mjumpcheck());
   }
   else if(mk && !rl)
   {
      _root.lmis1.gotoAndPlay(_root.control.mjumpcheck());
   }
   else if(!mk && !rl)
   {
      _root.lkan1.gotoAndPlay(_root.control.mjumpcheck());
   }
   else if(!mk && rl)
   {
      _root.rkan1.gotoAndPlay(_root.control.mjumpcheck());
   }
}
function mpress2(rl, mk)
{
   if(mk && rl)
   {
      _root.rmis2.gotoAndPlay(_root.control.mjumpcheck());
   }
   else if(mk && !rl)
   {
      _root.lmis2.gotoAndPlay(_root.control.mjumpcheck());
   }
   else if(!mk && !rl)
   {
      _root.lkan2.gotoAndPlay(_root.control.mjumpcheck());
   }
   else if(!mk && rl)
   {
      _root.rkan2.gotoAndPlay(_root.control.mjumpcheck());
   }
}
function mpress3(rl, mk)
{
   if(mk && rl)
   {
      _root.rmis3.gotoAndPlay(_root.control.mjumpcheck());
   }
   else if(mk && !rl)
   {
      _root.lmis3.gotoAndPlay(_root.control.mjumpcheck());
   }
   else if(!mk && !rl)
   {
      _root.lkan3.gotoAndPlay(_root.control.mjumpcheck());
   }
   else if(!mk && rl)
   {
      _root.rkan3.gotoAndPlay(_root.control.mjumpcheck());
   }
}
function setmkv1(rl, mk)
{
   if(mk && rl)
   {
      _root.control.setrmv1();
   }
   else if(mk && !rl)
   {
      _root.control.setlmv1();
   }
   else if(!mk && !rl)
   {
      _root.control.setlkv1();
   }
   else if(!mk && rl)
   {
      _root.control.setrkv1();
   }
}
function setmkv2(rl, mk)
{
   if(mk && rl)
   {
      _root.control.setrmv2();
   }
   else if(mk && !rl)
   {
      _root.control.setlmv2();
   }
   else if(!mk && !rl)
   {
      _root.control.setlkv2();
   }
   else if(!mk && rl)
   {
      _root.control.setrkv2();
   }
}
function setmkv3(rl, mk)
{
   if(mk && rl)
   {
      _root.control.setrmv3();
   }
   else if(mk && !rl)
   {
      _root.control.setlmv3();
   }
   else if(!mk && !rl)
   {
      _root.control.setlkv3();
   }
   else if(!mk && rl)
   {
      _root.control.setrkv3();
   }
}
function setrmv1()
{
   rmv1 = !rmv1;
   _root.rmis1._visible = rmv1;
}
function setrmv2()
{
   rmv2 = !rmv2;
   _root.rmis2._visible = rmv2;
}
function setrmv3()
{
   rmv3 = !rmv3;
   _root.rmis3._visible = rmv3;
}
function setrkv1()
{
   rkv1 = !rkv1;
   _root.rkan1._visible = rkv1;
   if(!rkv1)
   {
      _root.rkan1.gotoAndStop(1);
      _root.rkan1.rlash1.gotoAndStop(1);
      _root.rkan1.rbody1.gotoAndStop(1);
   }
   else
   {
      _root.rkan1.rlash1.gotoAndPlay(1);
      _root.rkan1.rbody1.gotoAndPlay(1);
   }
}
function setrkv2()
{
   rkv2 = !rkv2;
   _root.rkan2._visible = rkv2;
   if(!rkv2)
   {
      _root.rkan2.gotoAndStop(1);
      _root.rkan2.rlash2.gotoAndStop(1);
      _root.rkan2.rbody2.gotoAndStop(1);
   }
   else
   {
      _root.rkan2.rlash2.gotoAndPlay(1);
      _root.rkan2.rbody2.gotoAndPlay(1);
   }
}
function setrkv3()
{
   rkv3 = !rkv3;
   _root.rkan3._visible = rkv3;
   if(!rkv3)
   {
      _root.rkan3.gotoAndStop(1);
      _root.rkan3.rlash3.gotoAndStop(1);
      _root.rkan3.rbody3.gotoAndStop(1);
   }
   else
   {
      _root.rkan3.rlash3.gotoAndPlay(1);
      _root.rkan3.rbody3.gotoAndPlay(1);
   }
}
function setlmv1()
{
   lmv1 = !lmv1;
   _root.lmis1._visible = lmv1;
}
function setlmv2()
{
   lmv2 = !lmv2;
   _root.lmis2._visible = lmv2;
}
function setlmv3()
{
   lmv3 = !lmv3;
   _root.lmis3._visible = lmv3;
}
function setlkv1()
{
   lkv1 = !lkv1;
   _root.lkan1._visible = lkv1;
   if(!lkv1)
   {
      _root.lkan1.gotoAndStop(1);
      _root.lkan1.rlash1.gotoAndStop(1);
      _root.lkan1.rbody1.gotoAndStop(1);
   }
   else
   {
      _root.lkan1.rlash1.gotoAndPlay(1);
      _root.lkan1.rbody1.gotoAndPlay(1);
   }
}
function setlkv2()
{
   lkv2 = !lkv2;
   _root.lkan2._visible = lkv2;
   if(!lkv2)
   {
      _root.lkan2.gotoAndStop(1);
      _root.lkan2.rlash2.gotoAndStop(1);
      _root.lkan2.rbody2.gotoAndStop(1);
   }
   else
   {
      _root.lkan2.rlash2.gotoAndPlay(1);
      _root.lkan2.rbody2.gotoAndPlay(1);
   }
}
function setlkv3()
{
   lkv3 = !lkv3;
   _root.lkan3._visible = lkv3;
   if(!lkv3)
   {
      _root.lkan3.gotoAndStop(1);
      _root.lkan3.rlash3.gotoAndStop(1);
      _root.lkan3.rbody3.gotoAndStop(1);
   }
   else
   {
      _root.lkan3.rlash3.gotoAndPlay(1);
      _root.lkan3.rbody3.gotoAndPlay(1);
   }
}
function kansirjump(where)
{
   if(sir)
   {
      if(!rkv1 && free)
      {
         _root.control.setfree();
         if(!where)
         {
            _root.control.setsl();
            _root.control.ksetsiravis(false);
            _root.control.setvis();
            _root.control.setrkv1();
            _root.rkan1.gotoAndPlay("jumpout-left");
         }
         else if(where)
         {
            _root.control.setsr();
            _root.control.ksetsiravis(true);
            _root.control.setvis();
            _root.control.setrkv1();
            _root.rkan1.gotoAndPlay("jumpout-right");
         }
      }
      else if(!rkv2 && free)
      {
         _root.control.setfree();
         if(!where)
         {
            _root.control.setsl();
            _root.control.ksetsiravis(false);
            _root.control.setvis();
            _root.control.setrkv2();
            _root.rkan2.gotoAndPlay("jumpout-left");
         }
         else if(where)
         {
            _root.control.setsr();
            _root.control.ksetsiravis(true);
            _root.control.setvis();
            _root.control.setrkv2();
            _root.rkan2.gotoAndPlay("jumpout-right");
         }
      }
      else if(!rkv3 && free)
      {
         _root.control.setfree();
         if(!where)
         {
            _root.control.setsl();
            _root.control.ksetsiravis(false);
            _root.control.setvis();
            _root.control.setrkv3();
            _root.rkan3.gotoAndPlay("jumpout-left");
         }
         else if(where)
         {
            _root.control.setsr();
            _root.control.ksetsiravis(true);
            _root.control.setvis();
            _root.control.setrkv3();
            _root.rkan3.gotoAndPlay("jumpout-right");
         }
      }
   }
   else if(!sir)
   {
      if(!lkv1 && free)
      {
         _root.control.setfree();
         if(!where)
         {
            _root.control.setsl();
            _root.control.ksetsiravis(false);
            _root.control.setvis();
            _root.control.setlkv1();
            _root.lkan1.gotoAndPlay("jumpout-left");
         }
         else if(where)
         {
            _root.control.setsr();
            _root.control.ksetsiravis(true);
            _root.control.setvis();
            _root.control.setlkv1();
            _root.lkan1.gotoAndPlay("jumpout-right");
         }
      }
      else if(!lkv2 && free)
      {
         _root.control.setfree();
         if(!where)
         {
            _root.control.setsl();
            _root.control.ksetsiravis(false);
            _root.control.setvis();
            _root.control.setlkv2();
            _root.lkan2.gotoAndPlay("jumpout-left");
         }
         else if(where)
         {
            _root.control.setsr();
            _root.control.ksetsiravis(true);
            _root.control.setvis();
            _root.control.setlkv2();
            _root.lkan2.gotoAndPlay("jumpout-right");
         }
      }
      else if(!lkv3 && free)
      {
         _root.control.setfree();
         if(!where)
         {
            _root.control.setsl();
            _root.control.ksetsiravis(false);
            _root.control.setvis();
            _root.control.setlkv3();
            _root.lkan3.gotoAndPlay("jumpout-left");
         }
         else if(where)
         {
            _root.control.setsr();
            _root.control.ksetsiravis(true);
            _root.control.setvis();
            _root.control.setlkv3();
            _root.lkan3.gotoAndPlay("jumpout-right");
         }
      }
   }
}
function missirjump(where)
{
   if(sir)
   {
      if(!rmv1 && free)
      {
         _root.control.setfree();
         if(!where)
         {
            _root.control.setsl();
            _root.control.msetsiravis(false);
            _root.control.setvis();
            _root.control.setrmv1();
            _root.rmis1.gotoAndPlay("jumpout-left");
         }
         else if(where)
         {
            _root.control.setsr();
            _root.control.msetsiravis(true);
            _root.control.setvis();
            _root.control.setrmv1();
            _root.rmis1.gotoAndPlay("jumpout-right");
         }
      }
      else if(!rmv2 && free)
      {
         _root.control.setfree();
         if(!where)
         {
            _root.control.setsl();
            _root.control.msetsiravis(false);
            _root.control.setvis();
            _root.control.setrmv2();
            _root.rmis2.gotoAndPlay("jumpout-left");
         }
         else if(where)
         {
            _root.control.setsr();
            _root.control.msetsiravis(true);
            _root.control.setvis();
            _root.control.setrmv2();
            _root.rmis2.gotoAndPlay("jumpout-right");
         }
      }
      else if(!rmv3 && free)
      {
         _root.control.setfree();
         if(!where)
         {
            _root.control.setsl();
            _root.control.msetsiravis(false);
            _root.control.setvis();
            _root.control.setrmv3();
            _root.rmis3.gotoAndPlay("jumpout-left");
         }
         else if(where)
         {
            _root.control.setsr();
            _root.control.msetsiravis(true);
            _root.control.setvis();
            _root.control.setrmv3();
            _root.rmis3.gotoAndPlay("jumpout-right");
         }
      }
   }
   else if(!sir)
   {
      if(!lmv1 && free)
      {
         _root.control.setfree();
         if(!where)
         {
            _root.control.setsl();
            _root.control.msetsiravis(false);
            _root.control.setvis();
            _root.control.setlmv1();
            _root.lmis1.gotoAndPlay("jumpout-left");
         }
         else if(where)
         {
            _root.control.setsr();
            _root.control.msetsiravis(true);
            _root.control.setvis();
            _root.control.setlmv1();
            _root.lmis1.gotoAndPlay("jumpout-right");
         }
      }
      else if(!lmv2 && free)
      {
         _root.control.setfree();
         if(!where)
         {
            _root.control.setsl();
            _root.control.msetsiravis(false);
            _root.control.setvis();
            _root.control.setlmv2();
            _root.lmis2.gotoAndPlay("jumpout-left");
         }
         else if(where)
         {
            _root.control.setsr();
            _root.control.msetsiravis(true);
            _root.control.setvis();
            _root.control.setlmv2();
            _root.lmis2.gotoAndPlay("jumpout-right");
         }
      }
      else if(!lmv3 && free)
      {
         _root.control.setfree();
         if(!where)
         {
            _root.control.setsl();
            _root.control.msetsiravis(false);
            _root.control.setvis();
            _root.control.setlmv3();
            _root.lmis3.gotoAndPlay("jumpout-left");
         }
         else if(where)
         {
            _root.control.setsr();
            _root.control.msetsiravis(true);
            _root.control.setvis();
            _root.control.setlmv3();
            _root.lmis3.gotoAndPlay("jumpout-right");
         }
      }
   }
}
function checkgo()
{
   if(sir && free)
   {
      sir = !sir;
      shata = true;
      _root.go.gotoAndPlay("no");
      return "right-to-left";
   }
   if(!sir && free)
   {
      sir = !sir;
      shata = true;
      _root.go.gotoAndPlay("no");
      return "left-to-right";
   }
}
function yesorno()
{
   if(shata)
   {
      _root.go.gotoAndPlay("no");
   }
   else if((sl || sr) && free)
   {
      _root.go.gotoAndPlay("yes");
   }
   else if((!sl || sr) && free)
   {
      _root.go.gotoAndPlay("no");
   }
}
function arrive()
{
   shata = false;
   if(_root.control.checkarrive())
   {
      _root.go.gotoAndPlay("yes");
   }
}
function checkmov()
{
   if(!fail)
   {
      rk = 0;
      rm = 0;
      lk = 0;
      lm = 0;
      if(rkv1)
      {
         rk += 1;
      }
      if(rkv2)
      {
         rk += 1;
      }
      if(rkv3)
      {
         rk += 1;
      }
      if(lkv1)
      {
         lk += 1;
      }
      if(lkv2)
      {
         lk += 1;
      }
      if(lkv3)
      {
         lk += 1;
      }
      if(rmv1)
      {
         rm += 1;
      }
      if(rmv2)
      {
         rm += 1;
      }
      if(rmv3)
      {
         rm += 1;
      }
      if(lmv1)
      {
         lm += 1;
      }
      if(lmv2)
      {
         lm += 1;
      }
      if(lmv3)
      {
         lm += 1;
      }
      if(rk == 3 && rm == 1 || lk == 3 && lm == 1)
      {
         _root.gotoAndPlay("g3ves1");
         fail = true;
      }
      else if(rk == 3 && rm == 2 || lk == 3 && lm == 2)
      {
         _root.gotoAndPlay("g3ves2");
         fail = true;
      }
      else if(rk == 2 && rm == 1 || lk == 2 && lm == 1)
      {
         _root.gotoAndPlay("g2ves1");
         fail = true;
      }
   }
}
function checkarrive()
{
   if(!fail)
   {
      rk = 0;
      rm = 0;
      lk = 0;
      lm = 0;
      if(rkv1)
      {
         rk += 1;
      }
      if(rkv2)
      {
         rk += 1;
      }
      if(rkv3)
      {
         rk += 1;
      }
      if(lkv1)
      {
         lk += 1;
      }
      if(lkv2)
      {
         lk += 1;
      }
      if(lkv3)
      {
         lk += 1;
      }
      if(rmv1)
      {
         rm += 1;
      }
      if(rmv2)
      {
         rm += 1;
      }
      if(rmv3)
      {
         rm += 1;
      }
      if(lmv1)
      {
         lm += 1;
      }
      if(lmv2)
      {
         lm += 1;
      }
      if(lmv3)
      {
         lm += 1;
      }
      if(sir)
      {
         if(smlv)
         {
            rm += 1;
         }
         if(smrv)
         {
            rm += 1;
         }
         if(sklv)
         {
            rk += 1;
         }
         if(skrv)
         {
            rk += 1;
         }
      }
      else if(!sir)
      {
         if(smlv)
         {
            lm += 1;
         }
         if(smrv)
         {
            lm += 1;
         }
         if(sklv)
         {
            lk += 1;
         }
         if(skrv)
         {
            lk += 1;
         }
      }
      if(rk == 3 && rm == 1 || lk == 3 && lm == 1)
      {
         _root.gotoAndPlay("gtotal");
         fail = true;
      }
      else if(rk == 3 && rm == 2 || lk == 3 && lm == 2)
      {
         _root.gotoAndPlay("gtotal");
         fail = true;
      }
      else
      {
         if(!(rk == 2 && rm == 1 || lk == 2 && lm == 1))
         {
            return true;
         }
         _root.gotoAndPlay("gtotal");
         fail = true;
      }
   }
}
function checkans()
{
   if(rkv1 && rkv2 && !rkv3 || lkv1 && lkv2 && !lkv3 || rkv2 && !rkv1 && !rkv3 || lkv2 && !lkv1 && !rlv3 || rkv1 && !rkv3 && !rkv2 || lkv1 && !lkv3 && !lkv2)
   {
      result = "s21g";
      return result;
   }
   result = "s31g";
   return result;
}
function checkans2()
{
   if(rkv1 && rkv2 && !rkv3 || lkv1 && lkv2 && !lkv3 || !rkv2 && rkv1 && rkv3 || !lkv2 && lkv1 && lkv3)
   {
      result = "s321g";
      return result;
   }
   result = "s32g";
   return result;
}
function status31g()
{
   _root.go.gotoAndStop("sof");
   _root.rkan1.rlash1.gotoAndStop(1);
   _root.rkan1.rbody1.gotoAndStop(1);
   _root.rkan2.rlash2.gotoAndStop(1);
   _root.rkan2.rbody2.gotoAndStop(1);
   _root.rkan3.rlash3.gotoAndStop(1);
   _root.rkan3.rbody3.gotoAndStop(1);
   _root.lkan1.rlash1.gotoAndStop(1);
   _root.lkan1.rbody1.gotoAndStop(1);
   _root.lkan2.rlash2.gotoAndStop(1);
   _root.lkan2.rbody2.gotoAndStop(1);
   _root.lkan3.rlash3.gotoAndStop(1);
   _root.lkan3.rbody3.gotoAndStop(1);
   free = false;
   if(!sir)
   {
      if(rmv1)
      {
         _root.rmis1.gotoAndPlay("s31g");
      }
      else if(rmv2)
      {
         _root.rmis2.gotoAndPlay("s31g");
      }
      else if(rmv3)
      {
         _root.rmis3.gotoAndPlay("s31g");
      }
   }
   else if(sir)
   {
      if(lmv1)
      {
         _root.lmis1.gotoAndPlay("s31g");
      }
      else if(lmv2)
      {
         _root.lmis2.gotoAndPlay("s31g");
      }
      else if(lmv3)
      {
         _root.lmis3.gotoAndPlay("s31g");
      }
   }
}
function status32g()
{
   _root.go.gotoAndStop("sof");
   _root.rkan1.rlash1.gotoAndStop(1);
   _root.rkan1.rbody1.gotoAndStop(1);
   _root.rkan2.rlash2.gotoAndStop(1);
   _root.rkan2.rbody2.gotoAndStop(1);
   _root.rkan3.rlash3.gotoAndStop(1);
   _root.rkan3.rbody3.gotoAndStop(1);
   _root.lkan1.rlash1.gotoAndStop(1);
   _root.lkan1.rbody1.gotoAndStop(1);
   _root.lkan2.rlash2.gotoAndStop(1);
   _root.lkan2.rbody2.gotoAndStop(1);
   _root.lkan3.rlash3.gotoAndStop(1);
   _root.lkan3.rbody3.gotoAndStop(1);
   free = false;
   if(!sir)
   {
      if(rmv1 && rmv2)
      {
         _root.rmis2._visible = false;
         _root.rmis1.gotoAndPlay("s32g");
      }
      else if(rmv2 && rmv3)
      {
         _root.rmis3._visible = false;
         _root.rmis2.gotoAndPlay("s32g");
      }
      else if(rmv3 && rmv1)
      {
         _root.rmis1._visible = false;
         _root.rmis3.gotoAndPlay("s32g");
      }
   }
   else if(sir)
   {
      if(lmv1 && lmv2)
      {
         _root.lmis2._visible = false;
         _root.lmis1.gotoAndPlay("s32g");
      }
      else if(lmv2 && lmv3)
      {
         _root.lmis3._visible = false;
         _root.lmis2.gotoAndPlay("s32g");
      }
      else if(lmv3 && lmv1)
      {
         _root.lmis1._visible = false;
         _root.lmis3.gotoAndPlay("s32g");
      }
   }
}
function status21g()
{
   _root.go.gotoAndStop("sof");
   _root.rkan1.rlash1.gotoAndStop(1);
   _root.rkan1.rbody1.gotoAndStop(1);
   _root.rkan2.rlash2.gotoAndStop(1);
   _root.rkan2.rbody2.gotoAndStop(1);
   _root.rkan3.rlash3.gotoAndStop(1);
   _root.rkan3.rbody3.gotoAndStop(1);
   _root.lkan1.rlash1.gotoAndStop(1);
   _root.lkan1.rbody1.gotoAndStop(1);
   _root.lkan2.rlash2.gotoAndStop(1);
   _root.lkan2.rbody2.gotoAndStop(1);
   _root.lkan3.rlash3.gotoAndStop(1);
   _root.lkan3.rbody3.gotoAndStop(1);
   free = false;
   if(!sir)
   {
      if(rmv1)
      {
         _root.rmis1.gotoAndPlay("s31g");
      }
      else if(rmv2)
      {
         _root.rmis2.gotoAndPlay("s31g");
      }
      else if(rmv3)
      {
         _root.rmis3.gotoAndPlay("s31g");
      }
   }
   else if(sir)
   {
      if(lmv1)
      {
         _root.lmis1.gotoAndPlay("s31g");
      }
      else if(lmv2)
      {
         _root.lmis2.gotoAndPlay("s31g");
      }
      else if(lmv3)
      {
         _root.lmis3.gotoAndPlay("s31g");
      }
   }
}
function statusgtotal()
{
   _root.go.gotoAndStop("sof");
   _root.rkan1.rlash1.gotoAndStop(1);
   _root.rkan1.rbody1.gotoAndStop(1);
   _root.rkan2.rlash2.gotoAndStop(1);
   _root.rkan2.rbody2.gotoAndStop(1);
   _root.rkan3.rlash3.gotoAndStop(1);
   _root.rkan3.rbody3.gotoAndStop(1);
   _root.lkan1.rlash1.gotoAndStop(1);
   _root.lkan1.rbody1.gotoAndStop(1);
   _root.lkan2.rlash2.gotoAndStop(1);
   _root.lkan2.rbody2.gotoAndStop(1);
   _root.lkan3.rlash3.gotoAndStop(1);
   _root.lkan3.rbody3.gotoAndStop(1);
   free = false;
   if(sir)
   {
      if(rmv1 && !rmv2 && !rmv3)
      {
         _root.rmis1.gotoAndPlay("s31g");
      }
      else if(rmv2 && !rmv1 && !rmv3)
      {
         _root.rmis2.gotoAndPlay("s31g");
      }
      else if(rmv3 && !rmv1 && !rmv2)
      {
         _root.rmis3.gotoAndPlay("s31g");
      }
      else if(rmv1 && rmv2)
      {
         _root.rmis2._visible = false;
         _root.rmis1.gotoAndPlay("s32g");
      }
      else if(rmv2 && rmv3)
      {
         _root.rmis3._visible = false;
         _root.rmis2.gotoAndPlay("s32g");
      }
      else if(rmv3 && rmv1)
      {
         _root.rmis1._visible = false;
         _root.rmis3.gotoAndPlay("s32g");
      }
      else if(smrv && sklv)
      {
         _root.siras.zafa.gotoAndPlay("eating");
      }
      else if(smlv && skrv)
      {
         _root.siras.zafa.gotoAndPlay("eating");
      }
      else if(!sklv && !skrv && rkv3)
      {
         _root.siras.zafa.gotoAndPlay("vanish");
         _root.rkan3.gotoAndPlay("s21s");
      }
      else if(!sklv && !skrv && !rkv3)
      {
         _root.siras.zafa.gotoAndPlay("vanish");
         _root.rkan2.gotoAndPlay("s21s");
      }
   }
   else if(!sir)
   {
      if(lmv1 && !lmv2 && !lmv3)
      {
         _root.lmis1.gotoAndPlay("s31g");
      }
      else if(lmv2 && !lmv1 && !lmv3)
      {
         _root.lmis2.gotoAndPlay("s31g");
      }
      else if(lmv3 && !lmv1 && !lmv2)
      {
         _root.lmis3.gotoAndPlay("s31g");
      }
      else if(lmv1 && lmv2)
      {
         _root.lmis2._visible = false;
         _root.lmis1.gotoAndPlay("s32g");
      }
      else if(lmv2 && lmv3)
      {
         _root.lmis3._visible = false;
         _root.lmis2.gotoAndPlay("s32g");
      }
      else if(lmv3 && lmv1)
      {
         _root.lmis1._visible = false;
         _root.lmis3.gotoAndPlay("s32g");
      }
      else if(smrv && sklv)
      {
         _root.siras.zafa.gotoAndPlay("eating");
      }
      else if(smlv && skrv)
      {
         _root.siras.zafa.gotoAndPlay("eating");
      }
      else if(!sklv && !skrv && lkv3)
      {
         _root.siras.zafa.gotoAndPlay("vanish");
         _root.lkan3.gotoAndPlay("s21s");
      }
      else if(!sklv && !skrv && !lkv3)
      {
         _root.siras.zafa.gotoAndPlay("vanish");
         _root.lkan2.gotoAndPlay("s21s");
      }
   }
}
function plashon()
{
   lashon.start();
}
function pjumpin()
{
   jumpin.start();
}
function pjumpout()
{
   jumpout.start();
}
function pchest()
{
   chest.start();
}
function phea()
{
   hea.start();
}
function pdow()
{
   dow.start();
}
function peat()
{
   eat.start();
}
function pswal()
{
   swal.start();
}
